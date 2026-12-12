//! Relocates portable `SEMANTIC_WORLD` type-graph rows into the current `TypeStore`.

use crate::artifact::identity::StableOwnerCatalog;
use crate::field_key::FieldKey;
use crate::identity::{CallableId, DeclarationId, ImplId, VariantId};
use crate::scalar::StaticInt;
use crate::static_value::artifact::{PairedValueSource, reconstruct_paired_value};
use crate::static_value::store::{StaticValueRef, StaticValueStore};
use crate::traits::{AssociatedTypeRequirementId, TraitRef};
use crate::types::family::{FamilyMemberType, FamilyMemberTypeKind, FamilyOperationShape};
use crate::types::id::{KindId, RecordRowId, StaticDomainId, SurfaceRowId, TypeId, TypeLambdaId, TypeParameterId, VariantTypeId};
use crate::types::kind::{BinderMode, KindData, PackLane, ParameterClassifier};
use crate::types::parameter::{GenericParameterMode, SelfRole, SelfTypeTerm, TypeParameterData, TypeParameterOwner};
use crate::types::row::{
    AnonymousRecordRemainder, RecordRowField, RecordRowTail, StructuralMemberPresence, SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry,
    SurfaceRowTail,
};
use crate::types::store::{
    AlgebraicStaticTerm, AnonymousTupleRemainder, CallableParameterType, CallableType, LabeledTypePackElement, StaticArgument, StaticDomainData, TupleType,
    TupleTypeElement, TypeData, TypeStore,
};
use crate::types::type_lambda::{
    ScopedAnonymousRecordRemainder, ScopedCallableParameter, ScopedCallableType, ScopedLabeledTypePackElement, ScopedOpenRecord, ScopedPackProjectionLane,
    ScopedPackRemainder, ScopedPackType, ScopedProjectionSubject, ScopedRecordField, ScopedRecordRow, ScopedRecordRowTail, ScopedRecordTail,
    ScopedSurfaceRestEntry, ScopedSurfaceRouteArm, ScopedSurfaceRow, ScopedSurfaceRowEntry, ScopedSurfaceRowTail, ScopedTupleElement, ScopedTypeData,
    ScopedTypeMemberArgument, ScopedTypeMemberProjection,
};
use crate::types::type_member::{
    ConstTerm, ProjectionSubject, TypeLevelProjection, TypeMemberApplicationError, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector,
    resolve_intrinsic_projection_operation, resolve_scoped_intrinsic_projection_operation,
};
use crate::types::variance::Variance;
use num_bigint::BigInt;
use std::collections::HashSet;
use std::str::FromStr;
use telos_ast::ast::RestMode;
use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
use telos_compiler_artifact::semantic::static_value::ArtifactStaticValueId;
use telos_compiler_artifact::semantic::type_store as wire;
use telos_compiler_artifact::semantic::type_store::{
    ArtifactKindId, ArtifactRecordRowId, ArtifactScopedTypeId, ArtifactTypeId, ArtifactTypeParameterId, BinderModeV1, FamilyMemberKindV1, FieldKeyV1, KindV1,
    PackLaneV1, ParameterClassifierV1, ParameterModeV1, PresenceV1, ProjectionSubjectV1, RowTailV1, ScopedProjectionSubjectV1, ScopedRemainderV1,
    ScopedRowTailV1, ScopedSurfaceRowTailV1, ScopedSurfaceRowV1, ScopedTypeMemberArgumentV1, ScopedTypeV1, SelectorKindV1, SelectorSlotV1, StaticArgumentV1,
    StaticDomainV1, SurfaceRouteArmV1, SurfaceRowTailV1, SurfaceRowV1, TypeMemberArgumentV1, TypeMemberSelectorV1, TypeV1, VarianceV1,
};
use telos_compiler_artifact::{ArtifactError, ValidationError};
use telos_type_meta::allocation::AllocationBudget;

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct ReconstructedTypeGraph {
    pub store: TypeStore,
    pub types: Box<[TypeId]>,
    pub kinds: Box<[KindId]>,
    pub parameters: Box<[TypeParameterId]>,
    pub rows: Box<[RecordRowId]>,
    pub families: Box<[crate::types::family::FamilyTypeId]>,
    pub variants: Box<[VariantTypeId]>,
    pub static_domains: Box<[StaticDomainId]>,
    pub static_constructors: Box<[crate::types::id::AlgebraicStaticConstructorId]>,
    pub scoped: Box<[crate::types::id::ScopedTypeId]>,
    pub lambdas: Box<[TypeLambdaId]>,
    /// Paired values, in the reconstructed store's own value store.
    pub values: Box<[crate::static_value::StaticValueId]>,
}

/// Current-main semantic type authority reconstructed from an artifact's portable graph.
///
/// The row maps are private because their numeric indices are transport references, not
/// semantic identities. Downstream semantic-product reconstruction uses them only while
/// importing the same validated image.
#[derive(Clone, Debug)]
pub struct ImportedTypeGraph {
    pub(crate) inner: ReconstructedTypeGraph,
}

impl ImportedTypeGraph {
    pub fn store(&self) -> &TypeStore {
        &self.inner.store
    }

    #[allow(dead_code)]
    pub(crate) fn type_id(&self, artifact_id: ArtifactTypeId) -> Option<TypeId> {
        self.inner.types.get(artifact_id.0 as usize).copied()
    }
}

impl ReconstructedTypeGraph {
    #[cfg(test)]
    pub(crate) fn to_type_relocation(&self) -> crate::types::store::artifact::TypeRelocation {
        crate::types::store::artifact::TypeRelocation {
            store_id: self.store.id(),
            types: self.types.to_vec(),
            kinds: self.kinds.to_vec(),
            parameters: self.parameters.to_vec(),
            rows: self.rows.to_vec(),
            families: self.families.to_vec(),
            variants: self.variants.to_vec(),
            domains: self.static_domains.to_vec(),
            constructors: self.static_constructors.to_vec(),
            scoped: self.scoped.to_vec(),
            lambdas: self.lambdas.to_vec(),
            values: self.values.to_vec(),
        }
    }
}

pub(crate) fn reconstruct_type_graph(
    graph: &wire::TypeGraphV1,
    limits: &telos_compiler_artifact::limits::ValidationLimits,
    owners: &StableOwnerCatalog<'_>,
    allocations: &mut AllocationBudget,
) -> Result<ReconstructedTypeGraph, ArtifactError> {
    graph.validate(limits)?;
    graph.validate_scoped_tuple_topology(allocations)?;
    graph.validate_scoped_binders(limits, allocations)?;
    let mut importer = TypeGraphImporter::new(graph, owners, limits, allocations)?;

    // Resolving each table through the same memoized relocation path accepts
    // arbitrary acyclic row order while rejecting cycles the live interners
    // cannot represent.
    for index in 0..graph.types.len() {
        importer.resolve_type(index)?;
    }
    for index in 0..graph.kinds.len() {
        importer.resolve_kind(index)?;
    }
    for index in 0..graph.parameters.len() {
        importer.resolve_parameter(index)?;
    }
    for index in 0..graph.rows.len() {
        importer.resolve_row(index)?;
    }
    for index in 0..graph.families.len() {
        importer.resolve_family(index)?;
    }
    for index in 0..graph.variants.len() {
        importer.resolve_variant(index)?;
    }
    for index in 0..graph.static_domains.len() {
        importer.resolve_static_domain(index)?;
    }
    for index in 0..graph.static_constructors.len() {
        importer.resolve_static_constructor(index)?;
    }
    for index in 0..graph.scoped.len() {
        importer.resolve_scoped(index)?;
    }
    for index in 0..graph.lambdas.len() {
        importer.resolve_lambda(index)?;
    }
    for index in 0..graph.values.values.len() {
        importer.resolve_value(index)?;
    }
    for parameter in &graph.current_parameters {
        importer.resolve_parameter(parameter.0 as usize)?;
    }
    for override_row in &graph.variance_overrides {
        let owner = importer.declaration(&override_row.owner)?;
        importer
            .store
            .set_parameter_variance(owner, override_row.index, map_variance(override_row.variance.clone()));
    }

    importer.finish()
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum GraphNode {
    Type(usize),
    Kind(usize),
    Parameter(usize),
    Row(usize),
    Family(usize),
    Variant(usize),
    StaticDomain(usize),
    StaticConstructor(usize),
    Scoped(usize),
    Lambda(usize),
    Value(usize),
}

struct TypeGraphImporter<'a> {
    graph: &'a wire::TypeGraphV1,
    owners: &'a StableOwnerCatalog<'a>,
    limits: &'a telos_compiler_artifact::limits::ValidationLimits,
    allocations: &'a mut AllocationBudget,
    store: TypeStore,
    active: HashSet<GraphNode>,
    types: Vec<Option<TypeId>>,
    kinds: Vec<Option<KindId>>,
    parameters: Vec<Option<TypeParameterId>>,
    rows: Vec<Option<RecordRowId>>,
    families: Vec<Option<crate::types::family::FamilyTypeId>>,
    variants: Vec<Option<VariantTypeId>>,
    static_domains: Vec<Option<StaticDomainId>>,
    static_constructors: Vec<Option<crate::types::id::AlgebraicStaticConstructorId>>,
    scoped: Vec<Option<crate::types::id::ScopedTypeId>>,
    lambdas: Vec<Option<TypeLambdaId>>,
    /// Paired values relocated into the store's own value store (P2 §5.1).
    values: Vec<Option<StaticValueRef>>,
    parameter_slots: HashSet<(TypeParameterOwner, u32)>,
}

impl<'a> TypeGraphImporter<'a> {
    fn new(
        graph: &'a wire::TypeGraphV1,
        owners: &'a StableOwnerCatalog<'a>,
        limits: &'a telos_compiler_artifact::limits::ValidationLimits,
        allocations: &'a mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        fn slots<T>(allocations: &mut AllocationBudget, len: usize) -> Result<Vec<Option<T>>, ArtifactError> {
            let mut result = allocations.vector::<Option<T>>(len).map_err(ArtifactError::Allocation)?;
            result.resize_with(len, || None);
            Ok(result)
        }

        allocations
            .reserve_layout(std::alloc::Layout::new::<TypeStore>())
            .map_err(ArtifactError::Allocation)?;
        let store = TypeStore::new();

        let types = slots(allocations, graph.types.len())?;
        let kinds = slots(allocations, graph.kinds.len())?;
        let parameters = slots(allocations, graph.parameters.len())?;
        let rows = slots(allocations, graph.rows.len())?;
        let families = slots(allocations, graph.families.len())?;
        let variants = slots(allocations, graph.variants.len())?;
        let static_domains = slots(allocations, graph.static_domains.len())?;
        let static_constructors = slots(allocations, graph.static_constructors.len())?;
        let scoped = slots(allocations, graph.scoped.len())?;
        let lambdas = slots(allocations, graph.lambdas.len())?;
        let values = slots(allocations, graph.values.values.len())?;

        Ok(Self {
            graph,
            owners,
            limits,
            allocations,
            store,
            active: HashSet::new(),
            types,
            kinds,
            parameters,
            rows,
            families,
            variants,
            static_domains,
            static_constructors,
            scoped,
            lambdas,
            values,
            parameter_slots: HashSet::new(),
        })
    }

    fn resolve_value(&mut self, index: usize) -> Result<StaticValueRef, ArtifactError> {
        if let Some(value) = self
            .values
            .get(index)
            .ok_or_else(|| referential(format!("paired value row {index} is out of bounds")))?
        {
            return Ok(*value);
        }
        let node = GraphNode::Value(index);
        self.begin(node)?;
        let (graph, limits) = (self.graph, self.limits);
        let result = reconstruct_paired_value(&graph.values, ArtifactStaticValueId(index as u32), self, limits);
        self.end(node);
        let value = result?;
        self.values[index] = Some(value);
        Ok(value)
    }

    fn cycle(node: GraphNode) -> ArtifactError {
        referential(format!("semantic type graph contains an unrepresentable dependency cycle at {node:?}"))
    }

    fn begin(&mut self, node: GraphNode) -> Result<(), ArtifactError> {
        if !self.active.insert(node) {
            return Err(Self::cycle(node));
        }
        Ok(())
    }

    fn end(&mut self, node: GraphNode) {
        self.active.remove(&node);
    }

    fn declaration(&self, reference: &telos_type_meta::identity::StableDeclarationRef) -> Result<DeclarationId, ArtifactError> {
        self.owners
            .declaration(reference)
            .map_err(|_| referential(format!("unresolved or noncanonical stable declaration owner: {reference:?}")))
    }

    fn type_id(&mut self, id: ArtifactTypeId) -> Result<TypeId, ArtifactError> {
        self.resolve_type(id.0 as usize)
    }

    fn kind_id(&mut self, id: ArtifactKindId) -> Result<KindId, ArtifactError> {
        self.resolve_kind(id.0 as usize)
    }

    fn parameter_id(&mut self, id: ArtifactTypeParameterId) -> Result<TypeParameterId, ArtifactError> {
        self.resolve_parameter(id.0 as usize)
    }

    fn row_id(&mut self, id: ArtifactRecordRowId) -> Result<RecordRowId, ArtifactError> {
        self.resolve_row(id.0 as usize)
    }

    fn scoped_id(&mut self, id: ArtifactScopedTypeId) -> Result<crate::types::id::ScopedTypeId, ArtifactError> {
        self.resolve_scoped(id.0 as usize)
    }

    fn static_argument(&mut self, argument: &StaticArgumentV1) -> Result<StaticArgument, ArtifactError> {
        Ok(match argument {
            StaticArgumentV1::Term { term } => StaticArgument::Term(self.type_id(*term)?),
            StaticArgumentV1::RecordRow { row } => StaticArgument::RecordRow(self.row_id(*row)?),
            StaticArgumentV1::DynamicType => StaticArgument::DynamicType,
            StaticArgumentV1::Value { value } => StaticArgument::Value(self.resolve_value(value.0 as usize)?.value_id()),
        })
    }

    fn type_remainder(&mut self, remainder: &wire::TupleRemainderV1) -> Result<AnonymousTupleRemainder, ArtifactError> {
        Ok(match remainder {
            wire::TupleRemainderV1::None => AnonymousTupleRemainder::None,
            wire::TupleRemainderV1::Unconstrained => AnonymousTupleRemainder::Unconstrained,
            wire::TupleRemainderV1::Typed { ty } => AnonymousTupleRemainder::Typed(self.type_id(*ty)?),
        })
    }

    fn tuple_type(&mut self, tuple: &wire::TupleV1) -> Result<TupleType, ArtifactError> {
        let mut elements = self
            .allocations
            .vector::<TupleTypeElement>(tuple.elements.len())
            .map_err(ArtifactError::Allocation)?;
        for element in &tuple.elements {
            elements.push(TupleTypeElement {
                label: element.label.as_deref().map(str::to_owned).map(String::into_boxed_str),
                ty: self.type_id(element.ty)?,
            });
        }
        Ok(TupleType {
            elements: elements.into_boxed_slice(),
            positional_remainder: self.type_remainder(&tuple.positionals)?,
            labeled_remainder: self.type_remainder(&tuple.labeled)?,
        })
    }

    fn resolve_type(&mut self, index: usize) -> Result<TypeId, ArtifactError> {
        if let Some(id) = self.types.get(index).ok_or_else(|| referential(format!("type row {index} is out of bounds")))? {
            return Ok(*id);
        }
        let node = GraphNode::Type(index);
        self.begin(node)?;
        let graph = self.graph;
        let entry = graph
            .types
            .get(index)
            .ok_or_else(|| referential(format!("type row {index} is out of bounds")))?;
        let result = (|| {
            let kind = self.kind_id(entry.kind)?;
            let data = match &entry.form {
                TypeV1::Never => TypeData::Never,
                TypeV1::Unit => TypeData::Unit,
                TypeV1::Any => TypeData::Any,
                TypeV1::ClassObject { declaration } => TypeData::ClassObject {
                    declaration: self.declaration(declaration)?,
                },
                TypeV1::Nominal { declaration } => TypeData::Nominal {
                    declaration: self.declaration(declaration)?,
                },
                TypeV1::StaticDomainForm { domain } => TypeData::StaticDomainForm {
                    domain: self.resolve_static_domain(domain.0 as usize)?,
                },
                TypeV1::Applied { origin, arguments } => {
                    let origin = self.type_id(*origin)?;
                    let mut converted = self.allocations.vector::<StaticArgument>(arguments.len()).map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(self.static_argument(argument)?);
                    }
                    TypeData::Applied {
                        origin,
                        arguments: converted.into_boxed_slice(),
                    }
                }
                TypeV1::StaticApplication {
                    definition,
                    arguments,
                    result_kind,
                } => {
                    let mut converted = self.allocations.vector::<StaticArgument>(arguments.len()).map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(StaticArgument::Term(self.type_id(*argument)?));
                    }
                    TypeData::StaticApplication {
                        definition: self.declaration(definition)?,
                        arguments: converted.into_boxed_slice(),
                        result_kind: self.kind_id(*result_kind)?,
                    }
                }
                TypeV1::StaticApplicationArgs {
                    definition,
                    arguments,
                    result_kind,
                } => {
                    let mut converted = self.allocations.vector::<StaticArgument>(arguments.len()).map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(self.static_argument(argument)?);
                    }
                    TypeData::StaticApplication {
                        definition: self.declaration(definition)?,
                        arguments: converted.into_boxed_slice(),
                        result_kind: self.kind_id(*result_kind)?,
                    }
                }
                TypeV1::ExactCase { variant, enum_type } => TypeData::ExactCase {
                    variant: self.resolve_variant(variant.0 as usize)?,
                    enum_type: self.type_id(*enum_type)?,
                },
                TypeV1::Union { members } => {
                    let mut converted = self.allocations.vector::<TypeId>(members.len()).map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::Union(converted.into_boxed_slice())
                }
                TypeV1::Intersection { members } => {
                    let mut converted = self.allocations.vector::<TypeId>(members.len()).map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::Intersection(converted.into_boxed_slice())
                }
                TypeV1::Tuple { tuple } => TypeData::Tuple(self.tuple_type(tuple)?),
                TypeV1::Record { row } => TypeData::Record(self.row_id(*row)?),
                TypeV1::Surface { row } => TypeData::Surface(self.import_surface_row(row)?),
                TypeV1::SurfaceRow { row } => TypeData::SurfaceRow(self.import_surface_row(row)?),
                TypeV1::RecursiveSurface { row } => TypeData::RecursiveSurface(self.import_surface_row(row)?),
                TypeV1::SurfaceSelf { binder } => TypeData::SurfaceSelf(*binder),
                TypeV1::TypePack { members } => {
                    let mut converted = self.allocations.vector::<TypeId>(members.len()).map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::TypePack(converted.into_boxed_slice())
                }
                TypeV1::OpenTypePack { fixed, remainder } => {
                    let mut converted = self.allocations.vector::<TypeId>(fixed.len()).map_err(ArtifactError::Allocation)?;
                    for member in fixed {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::OpenTypePack {
                        fixed: converted.into_boxed_slice(),
                        remainder: self.type_remainder(remainder)?,
                    }
                }
                TypeV1::LabeledTypePack { members } => {
                    let mut converted = self
                        .allocations
                        .vector::<LabeledTypePackElement>(members.len())
                        .map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(LabeledTypePackElement {
                            label: member.label.as_str().into(),
                            element: self.type_id(member.ty)?,
                        });
                    }
                    TypeData::LabeledTypePack(converted.into_boxed_slice())
                }
                TypeV1::OpenLabeledTypePack { fixed, remainder } => {
                    let mut converted = self
                        .allocations
                        .vector::<LabeledTypePackElement>(fixed.len())
                        .map_err(ArtifactError::Allocation)?;
                    for member in fixed {
                        converted.push(LabeledTypePackElement {
                            label: member.label.as_str().into(),
                            element: self.type_id(member.ty)?,
                        });
                    }
                    TypeData::OpenLabeledTypePack {
                        fixed: converted.into_boxed_slice(),
                        remainder: self.type_remainder(remainder)?,
                    }
                }
                TypeV1::CompleteTypePack { positionals, labeled } => TypeData::CompleteTypePack {
                    positionals: self.type_id(*positionals)?,
                    labeled: self.type_id(*labeled)?,
                },
                TypeV1::TypePackConcat { members } => {
                    let mut converted = self.allocations.vector::<TypeId>(members.len()).map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::TypePackConcat(converted.into_boxed_slice())
                }
                TypeV1::LabeledTypePackConcat { members } => {
                    let mut converted = self.allocations.vector::<TypeId>(members.len()).map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(self.type_id(*member)?);
                    }
                    TypeData::LabeledTypePackConcat(converted.into_boxed_slice())
                }
                TypeV1::TupleFromPacks { positionals, labeled } => TypeData::TupleFromPacks {
                    positionals: self.type_id(*positionals)?,
                    labeled: self.type_id(*labeled)?,
                },
                TypeV1::Pack { pack } => TypeData::Pack(crate::types::store::PackType {
                    elements: self.tuple_type(pack)?.elements,
                    positional_remainder: self.type_remainder(&pack.positionals)?,
                    labeled_remainder: self.type_remainder(&pack.labeled)?,
                }),
                TypeV1::PackFromPacks { positionals, labeled } => TypeData::PackFromPacks {
                    positionals: self.type_id(*positionals)?,
                    labeled: self.type_id(*labeled)?,
                },
                TypeV1::CallableFromPacks { positionals, labeled, result } => TypeData::CallableFromPacks {
                    positionals: self.type_id(*positionals)?,
                    labeled: self.type_id(*labeled)?,
                    return_type: self.type_id(*result)?,
                },
                TypeV1::Callable { callable } => {
                    let mut parameters = self
                        .allocations
                        .vector::<CallableParameterType>(callable.parameters.len())
                        .map_err(ArtifactError::Allocation)?;
                    for parameter in &callable.parameters {
                        parameters.push(CallableParameterType {
                            label: parameter.label.as_deref().map(str::to_owned).map(String::into_boxed_str),
                            ty: self.type_id(parameter.ty)?,
                            rest: map_rest_mode(parameter.rest.clone()),
                            rest_value: parameter.rest.value_kind(),
                        });
                    }
                    TypeData::Callable(CallableType {
                        parameters: parameters.into_boxed_slice(),
                        return_type: self.type_id(callable.result)?,
                    })
                }
                TypeV1::Family { family } => {
                    let family_type = self.resolve_family(family.0 as usize)?;
                    TypeData::Family(family_type)
                }
                TypeV1::Parameter { parameter } => TypeData::Parameter(self.parameter_id(*parameter)?),
                TypeV1::Lambda { lambda } => TypeData::Lambda(self.resolve_lambda(lambda.0 as usize)?),
                TypeV1::SelfType { self_type } => TypeData::SelfType(SelfTypeTerm {
                    owner: self.declaration(&self_type.owner)?,
                    side: super::identity::dispatch_side(self_type.side),
                    role: match self_type.role.clone() {
                        wire::SelfRoleV1::InstanceType => SelfRole::InstanceType,
                        wire::SelfRoleV1::ReceiverValue => SelfRole::ReceiverValue,
                    },
                }),
                TypeV1::AssociatedProjection { projection } => TypeData::AssociatedProjection(crate::types::store::AssociatedTypeProjection {
                    subject: self.type_id(projection.subject)?,
                    trait_ref: TraitRef::new(self.declaration(&projection.trait_owner)?, self.resolve_types(&projection.trait_arguments)?),
                    requirement: AssociatedTypeRequirementId {
                        owner: self.declaration(&projection.requirement_owner)?,
                        index: projection.requirement_index,
                    },
                }),
                TypeV1::Existential {
                    trait_owner,
                    trait_arguments,
                    associated,
                } => {
                    let trait_ref = TraitRef::new(self.declaration(trait_owner)?, self.resolve_types(trait_arguments)?);
                    let mut bindings = self
                        .allocations
                        .vector::<(AssociatedTypeRequirementId, TypeId)>(associated.len())
                        .map_err(ArtifactError::Allocation)?;
                    for binding in associated {
                        bindings.push((
                            AssociatedTypeRequirementId {
                                owner: self.declaration(&binding.requirement_owner)?,
                                index: binding.requirement_index,
                            },
                            self.type_id(binding.ty)?,
                        ));
                    }
                    if bindings.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
                        return Err(referential("existential associated bindings are not strictly sorted"));
                    }
                    TypeData::Existential {
                        trait_ref,
                        associated: bindings.into_boxed_slice(),
                    }
                }
                TypeV1::TypeMemberProjection { projection } => {
                    let subject = match projection.subject.clone() {
                        ProjectionSubjectV1::Type { ty } => ProjectionSubject::Type(self.type_id(ty)?),
                        ProjectionSubjectV1::RecordRow { row } => ProjectionSubject::RecordRow(self.row_id(row)?),
                    };
                    let selector = map_member_selector(projection.selector.clone());
                    let mut arguments = self
                        .allocations
                        .vector::<TypeMemberArgument>(projection.arguments.len())
                        .map_err(ArtifactError::Allocation)?;
                    for argument in &projection.arguments {
                        arguments.push(match argument {
                            TypeMemberArgumentV1::Type { ty } => TypeMemberArgument::Type(self.type_id(*ty)?),
                            TypeMemberArgumentV1::ConstInt { decimal } => TypeMemberArgument::Const(ConstTerm::Int(parse_static_int(decimal)?)),
                            TypeMemberArgumentV1::SelectorPattern { pattern } => TypeMemberArgument::Const(ConstTerm::SelectorPattern(
                                crate::types::store::artifact::pattern_argument_in(pattern, self.allocations)?,
                            )),
                            TypeMemberArgumentV1::RecordRow { row } => TypeMemberArgument::RecordRow(self.row_id(*row)?),
                        });
                    }
                    let arguments = arguments.into_boxed_slice();
                    let source_declaration = projection
                        .source
                        .as_ref()
                        .map(|source| {
                            Ok::<TypeMemberDeclarationId, ArtifactError>(TypeMemberDeclarationId::new(
                                self.declaration(&source.owner)?,
                                if source.selector.as_ref() == "[]" {
                                    TypeMemberSelector::Subscript
                                } else {
                                    TypeMemberSelector::Named(source.selector.clone())
                                },
                            ))
                        })
                        .transpose()?;
                    match resolve_intrinsic_projection_operation(&mut self.store, None, &subject, &selector, &arguments, source_declaration.as_ref(), kind) {
                        Ok(_) | Err(TypeMemberApplicationError::NotIntrinsic) => {}
                        Err(error) => {
                            return Err(referential(format!("invalid intrinsic type-member projection in artifact: {error:?}")));
                        }
                    }
                    let viewer = projection
                        .viewer
                        .as_ref()
                        .map(|module| {
                            self.owners
                                .module(module)
                                .map_err(|_| referential(format!("unresolved viewer module: {module:?}")))
                        })
                        .transpose()?;
                    TypeData::TypeMemberProjection(TypeLevelProjection {
                        subject,
                        selector,
                        arguments,
                        source_declaration,
                        viewer,
                    })
                }
                TypeV1::ConstInt { decimal } => TypeData::ConstInt(parse_static_int(decimal)?),
                TypeV1::Exact { value } => TypeData::Exact(self.resolve_value(value.0 as usize)?.value_id()),
                TypeV1::StaticData {
                    domain,
                    constructor,
                    arguments,
                } => {
                    let mut converted = self.allocations.vector::<StaticArgument>(arguments.len()).map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(self.static_argument(argument)?);
                    }
                    TypeData::StaticData(AlgebraicStaticTerm {
                        domain: self.resolve_static_domain(domain.0 as usize)?,
                        constructor: self.resolve_static_constructor(constructor.0 as usize)?,
                        arguments: converted.into_boxed_slice(),
                    })
                }
                TypeV1::TypeForm { kind } => TypeData::TypeForm(self.kind_id(*kind)?),
                TypeV1::BoundType { level } => TypeData::BoundType(*level),
            };
            self.validate_and_intern_type(data, kind)
        })();
        self.end(node);
        let id = result?;
        self.types[index] = Some(id);
        Ok(id)
    }

    fn resolve_types(&mut self, ids: &[ArtifactTypeId]) -> Result<Vec<TypeId>, ArtifactError> {
        let mut result = self.allocations.vector::<TypeId>(ids.len()).map_err(ArtifactError::Allocation)?;
        for id in ids {
            result.push(self.type_id(*id)?);
        }
        Ok(result)
    }

    fn import_surface_arm(&mut self, wire: &SurfaceRouteArmV1) -> Result<SurfaceRouteArm, ArtifactError> {
        Ok(SurfaceRouteArm {
            signature: self.type_id(wire.signature)?,
            is_final: wire.is_final,
            routable: wire.routable,
        })
    }

    fn import_surface_row(&mut self, wire: &SurfaceRowV1) -> Result<SurfaceRowId, ArtifactError> {
        let mut entries = Vec::with_capacity(wire.entries.len());
        for entry in &wire.entries {
            let selector = Selector::try_decode_exact(&entry.selector_encoded).map_err(|_| referential("invalid surface entry selector"))?;
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in &entry.arms {
                arms.push(self.import_surface_arm(arm)?);
            }
            entries.push(SurfaceRowEntry {
                selector,
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut rest_entries = Vec::with_capacity(wire.rest_entries.len());
        for entry in &wire.rest_entries {
            let domain = telos_common::selector::SurfaceRestDomain::try_decode(&entry.pattern_encoded)
                .map_err(|_| referential("invalid surface rest selector pattern"))?;
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in &entry.arms {
                arms.push(self.import_surface_arm(arm)?);
            }
            rest_entries.push(SurfaceRestEntry {
                domain,
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let tail = match &wire.tail {
            SurfaceRowTailV1::Closed => SurfaceRowTail::Closed,
            SurfaceRowTailV1::Open => SurfaceRowTail::Open,
            SurfaceRowTailV1::Parameter { parameter } => SurfaceRowTail::Parameter(self.parameter_id(*parameter)?),
            SurfaceRowTailV1::Projection { ty } => SurfaceRowTail::Projection(self.type_id(*ty)?),
        };
        let row = SurfaceRowData::new(entries, rest_entries, tail).map_err(|error| referential(error.to_string()))?;
        Ok(self.store.intern_surface_row(row))
    }

    fn validate_and_intern_type(&mut self, data: TypeData, declared_kind: KindId) -> Result<TypeId, ArtifactError> {
        let id = match data {
            TypeData::Exact(value) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("exact type has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::Exact(value), KindId::TYPE)
            }
            TypeData::Existential { trait_ref, associated } => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("existential type has a non-Type kind"));
                }
                self.store.existential(trait_ref, associated.into_vec())
            }
            TypeData::Never => self.store.never(),
            TypeData::Unit => self.store.unit(),
            TypeData::Any => self.store.any(),
            TypeData::ClassObject { declaration } => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("class-object form has a non-Type kind"));
                }
                self.store.class_object_type(declaration)
            }
            TypeData::Nominal { declaration } => self.store.nominal_form(declaration, declared_kind),
            TypeData::StaticDomainForm { domain } => {
                let expected = self.store.static_domain_kind(domain);
                if expected != declared_kind {
                    return Err(referential("static-domain form has an inconsistent declared kind"));
                }
                self.store.intern_with_kind(TypeData::StaticDomainForm { domain }, expected)
            }
            TypeData::Applied { origin, arguments } => {
                let mut argument_kinds = self.allocations.vector::<KindId>(arguments.len()).map_err(ArtifactError::Allocation)?;
                for argument in &arguments {
                    argument_kinds.push(match argument {
                        StaticArgument::Term(ty) => self.store.kind_of(*ty),
                        StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
                        // A value argument is classified by its value type, so it fills a `Type`-kinded slot.
                        StaticArgument::DynamicType | StaticArgument::Value(_) => KindId::TYPE,
                    });
                }
                let actual_kind = self
                    .store
                    .apply_kind(self.store.kind_of(origin), &argument_kinds)
                    .map_err(|error| referential(format!("invalid applied type form: {error}")))?;
                if actual_kind != declared_kind {
                    return Err(referential("applied type form has an inconsistent declared kind"));
                }
                self.store
                    .apply_static_form(origin, &arguments)
                    .map_err(|error| referential(format!("invalid applied type form: {error}")))?
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                if result_kind != declared_kind {
                    return Err(referential("static application has an inconsistent declared result kind"));
                }
                self.store.intern_with_kind(
                    TypeData::StaticApplication {
                        definition,
                        arguments,
                        result_kind,
                    },
                    result_kind,
                )
            }
            TypeData::ExactCase { variant, enum_type } => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("exact case type has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::ExactCase { variant, enum_type }, declared_kind)
            }
            TypeData::Union(members) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("union type has a non-Type kind"));
                }
                if members.iter().any(|member| !self.store.is_proper_type(*member)) {
                    return Err(referential("union member is not a proper type"));
                }
                self.store.union(&members)
            }
            TypeData::Intersection(members) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("intersection type has a non-Type kind"));
                }
                if members.iter().any(|member| !self.store.is_proper_type(*member)) {
                    return Err(referential("intersection member is not a proper type"));
                }
                self.store.intersection(&members)
            }
            TypeData::Tuple(tuple) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("tuple type has a non-Type kind"));
                }
                // Do not repair a noncanonical wire identity during relocation.
                if (tuple.elements.is_empty() && tuple.is_closed())
                    || [tuple.positional_remainder, tuple.labeled_remainder].contains(&AnonymousTupleRemainder::Typed(self.store.never()))
                {
                    return Err(referential("noncanonical Tuple shape; rebuild the artifact"));
                }
                self.store.try_open_tuple(tuple.elements, tuple.positional_remainder, tuple.labeled_remainder)
                    .map_err(|error| referential(error.to_string()))?
            }
            TypeData::Record(row) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("record type has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::Record(row), declared_kind)
            }
            TypeData::Surface(row) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("surface type has a non-Type kind"));
                }
                self.store.surface_from_row(row)
            }
            TypeData::SurfaceRow(row) => {
                if declared_kind != KindId::SELECTOR_ROW {
                    return Err(referential("surface row has a non-SelectorRow kind"));
                }
                self.store.surface_row_type(row)
            }
            TypeData::RecursiveSurface(row) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("recursive surface type has a non-Type kind"));
                }
                self.store.recursive_surface(row)
            }
            TypeData::SurfaceSelf(binder) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("surface self binder has a non-Type kind"));
                }
                self.store.surface_self(binder)
            }
            TypeData::TypePack(elements) => self.store.type_pack(elements).map_err(|error| referential(error.to_string()))?,
            TypeData::OpenTypePack { fixed, remainder } => self
                .store
                .open_type_pack(fixed, remainder)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::LabeledTypePack(elements) => self.store.labeled_type_pack(elements).map_err(|error| referential(error.to_string()))?,
            TypeData::OpenLabeledTypePack { fixed, remainder } => self
                .store
                .open_labeled_type_pack(fixed, remainder)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::CompleteTypePack { positionals, labeled } => self
                .store
                .complete_type_pack(positionals, labeled)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::TypePackConcat(elements) => self.store.type_pack_concat(&elements).map_err(|error| referential(error.to_string()))?,
            TypeData::LabeledTypePackConcat(elements) => self.store.labeled_type_pack_concat(&elements).map_err(|error| referential(error.to_string()))?,
            TypeData::TupleFromPacks { positionals, labeled } => self
                .store
                .tuple_from_packs(positionals, labeled)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::Pack(pack) => self
                .store
                .open_pack(pack.elements, pack.positional_remainder, pack.labeled_remainder)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::PackFromPacks { positionals, labeled } => self
                .store
                .pack_from_packs(positionals, labeled)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self
                .store
                .callable_from_packs(positionals, labeled, return_type)
                .map_err(|error| referential(error.to_string()))?,
            TypeData::Callable(callable) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("callable type has a non-Type kind"));
                }
                for parameter in callable.parameters.iter() {
                    if !self.store.is_proper_type(parameter.ty) {
                        return Err(referential("callable parameter is not a proper type"));
                    }
                }
                if !self.store.is_proper_type(callable.return_type) {
                    return Err(referential("callable result is not a proper type"));
                }
                self.store.callable(callable)
            }
            TypeData::Family(family) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("family type has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::Family(family), declared_kind)
            }
            TypeData::Parameter(parameter) => {
                if declared_kind == KindId::RECORD_ROW || self.store.type_parameter(parameter).kind != declared_kind {
                    return Err(referential("parameter form has an inconsistent kind"));
                }
                self.store.parameter_form(parameter)
            }
            TypeData::Lambda(lambda) => {
                let result = self.store.type_lambda(lambda);
                if self.store.kind_of(result) != declared_kind {
                    return Err(referential("lambda form has an inconsistent kind"));
                }
                result
            }
            TypeData::SelfType(term) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("Self form has a non-Type kind"));
                }
                self.store.self_type(term)
            }
            TypeData::AssociatedProjection(projection) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("associated projection has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::AssociatedProjection(projection), declared_kind)
            }
            TypeData::TypeMemberProjection(projection) => self.store.type_member_projection(projection, declared_kind),
            TypeData::ConstInt(value) => {
                let result = self.store.const_int(value);
                if self.store.kind_of(result) != declared_kind {
                    return Err(referential("integer constant has an inconsistent static-domain kind"));
                }
                result
            }
            TypeData::StaticData(term) => {
                let result = self
                    .store
                    .static_data(term.domain, term.constructor, term.arguments)
                    .map_err(|error| referential(error.to_string()))?;
                if self.store.kind_of(result) != declared_kind {
                    return Err(referential("static data term has an inconsistent static-domain kind"));
                }
                result
            }
            TypeData::TypeForm(kind) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("TypeForm has a non-Type kind"));
                }
                self.store.type_form(kind)
            }
            TypeData::BoundType(level) => {
                if declared_kind != KindId::TYPE {
                    return Err(referential("BoundType has a non-Type kind"));
                }
                self.store.intern_with_kind(TypeData::BoundType(level), declared_kind)
            }
        };
        if self.store.kind_of(id) != declared_kind {
            return Err(referential("reconstructed type form does not match its declared kind"));
        }
        Ok(id)
    }

    fn resolve_kind(&mut self, index: usize) -> Result<KindId, ArtifactError> {
        if let Some(id) = self.kinds.get(index).ok_or_else(|| referential(format!("kind row {index} is out of bounds")))? {
            return Ok(*id);
        }
        let node = GraphNode::Kind(index);
        self.begin(node)?;
        let graph = self.graph;
        let form = graph
            .kinds
            .get(index)
            .ok_or_else(|| referential(format!("kind row {index} is out of bounds")))?;
        let result: Result<KindId, ArtifactError> = (|| {
            let data = match form {
                KindV1::Type => KindData::Type,
                KindV1::SelectorRow => KindData::SelectorRow,
                KindV1::RecordRow => KindData::Row {
                    field: self.store.type_classifier(),
                },
                KindV1::TypePack => KindData::PackRepr {
                    lane: PackLane::Positional,
                    element: self.store.type_classifier(),
                },
                KindV1::LabeledTypePack => KindData::PackRepr {
                    lane: PackLane::Labeled,
                    element: self.store.type_classifier(),
                },
                KindV1::CompleteTypePack => KindData::PackRepr {
                    lane: PackLane::Complete,
                    element: self.store.type_classifier(),
                },
                KindV1::Row { field } => KindData::Row { field: self.type_id(*field)? },
                KindV1::Arrow { parameters, result } => {
                    let params = parameters
                        .iter()
                        .map(|p| {
                            Ok(ParameterClassifier {
                                mode: match p.mode {
                                    BinderModeV1::Single => BinderMode::Single,
                                    BinderModeV1::Positional => BinderMode::Positional,
                                    BinderModeV1::Labeled => BinderMode::Labeled,
                                    BinderModeV1::Complete => BinderMode::Complete,
                                    BinderModeV1::Fields => BinderMode::Fields,
                                },
                                element: self.type_id(p.element)?,
                            })
                        })
                        .collect::<Result<Vec<_>, ArtifactError>>()?
                        .into_boxed_slice();
                    KindData::Arrow {
                        parameters: params,
                        result: self.type_id(*result)?,
                    }
                }
                KindV1::LegacyArrow { .. } => return Err(ValidationError::ReferentialIntegrity("legacy arrow kind in artifact".into()).into()),
                KindV1::Bound { level } => KindData::Bound { level: *level },
                KindV1::PackRepr { lane, element } => KindData::PackRepr {
                    lane: match lane {
                        PackLaneV1::Positionals => PackLane::Positional,
                        PackLaneV1::Labeled => PackLane::Labeled,
                        PackLaneV1::Complete => PackLane::Complete,
                    },
                    element: self.type_id(*element)?,
                },
                KindV1::StaticDomain { domain } => KindData::StaticDomain(self.resolve_static_domain(domain.0 as usize)?),
            };
            Ok(self.store.intern_kind(data))
        })();
        self.end(node);
        let id = result?;
        self.kinds[index] = Some(id);
        Ok(id)
    }

    fn resolve_kinds(&mut self, ids: &[ArtifactKindId]) -> Result<Vec<KindId>, ArtifactError> {
        let mut result = self.allocations.vector::<KindId>(ids.len()).map_err(ArtifactError::Allocation)?;
        for id in ids {
            result.push(self.kind_id(*id)?);
        }
        Ok(result)
    }

    fn resolve_parameter(&mut self, index: usize) -> Result<TypeParameterId, ArtifactError> {
        if let Some(id) = self
            .parameters
            .get(index)
            .ok_or_else(|| referential(format!("parameter row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Parameter(index);
        self.begin(node)?;
        let graph = self.graph;
        let row = graph
            .parameters
            .get(index)
            .ok_or_else(|| referential(format!("parameter row {index} is out of bounds")))?;
        let result = (|| {
            let owner = match &row.owner {
                wire::ParameterOwnerV1::Declaration { owner } => TypeParameterOwner::Declaration(self.declaration(owner)?),
                wire::ParameterOwnerV1::Callable { owner } => TypeParameterOwner::Callable(self.callable(owner)?),
                wire::ParameterOwnerV1::Impl { owner } => TypeParameterOwner::Impl(self.implementation(owner)?),
            };
            if !self.parameter_slots.insert((owner.clone(), row.index)) {
                return Err(referential("duplicate parameter owner/index in type graph"));
            }
            let value_classifier = row.value_classifier.map(|classifier| self.type_id(classifier)).transpose()?;
            let data = TypeParameterData::new(owner, row.index, row.name.as_str(), self.kind_id(row.kind)?)
                .with_optional_value_classifier(value_classifier)
                .with_variance(map_variance(row.variance.clone()))
                .with_mode(map_parameter_mode(row.mode.clone()));
            Ok(self.store.intern_type_parameter(data))
        })();
        self.end(node);
        let id = result?;
        self.parameters[index] = Some(id);
        Ok(id)
    }

    fn resolve_row(&mut self, index: usize) -> Result<RecordRowId, ArtifactError> {
        if let Some(id) = self
            .rows
            .get(index)
            .ok_or_else(|| referential(format!("record row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Row(index);
        self.begin(node)?;
        let graph = self.graph;
        let row = graph
            .rows
            .get(index)
            .ok_or_else(|| referential(format!("record row {index} is out of bounds")))?;
        let result = (|| {
            let mut fields = self.allocations.vector::<RecordRowField>(row.fields.len()).map_err(ArtifactError::Allocation)?;
            for field in &row.fields {
                fields.push(RecordRowField {
                    key: self.field_key(&field.key)?,
                    ty: self.type_id(field.ty)?,
                    presence: map_presence(field.presence.clone()),
                });
            }
            let tail = match row.tail.clone() {
                RowTailV1::Closed => RecordRowTail::Closed,
                RowTailV1::Unconstrained { key_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
                    key_type: self.type_id(key_type)?,
                }),
                RowTailV1::Typed { key_type, value_type } => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: self.type_id(key_type)?,
                    value_type: self.type_id(value_type)?,
                }),
                RowTailV1::Parameter { parameter } => RecordRowTail::Parameter(self.parameter_id(parameter)?),
                RowTailV1::Projection { ty } => RecordRowTail::Projection(self.type_id(ty)?),
            };
            self.store.record_row_checked(fields, tail).map_err(|error| referential(error.to_string()))
        })();
        self.end(node);
        let id = result?;
        self.rows[index] = Some(id);
        Ok(id)
    }

    fn resolve_family(&mut self, index: usize) -> Result<crate::types::family::FamilyTypeId, ArtifactError> {
        if let Some(id) = self
            .families
            .get(index)
            .ok_or_else(|| referential(format!("family row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Family(index);
        self.begin(node)?;
        let graph = self.graph;
        let family = graph
            .families
            .get(index)
            .ok_or_else(|| referential(format!("family row {index} is out of bounds")))?;
        let result = (|| {
            let mut members = self
                .allocations
                .vector::<FamilyMemberType>(family.members.len())
                .map_err(ArtifactError::Allocation)?;
            for member in &family.members {
                let operation = FamilyOperationShape::new(
                    map_selector_kind(member.operation.kind.clone()),
                    member.operation.slots.iter().map(map_selector_slot).collect::<Vec<_>>().into_boxed_slice(),
                );
                members.push(FamilyMemberType {
                    operation,
                    member_kind: match member.kind.clone() {
                        FamilyMemberKindV1::Value => FamilyMemberTypeKind::Value,
                        FamilyMemberKindV1::Callable => FamilyMemberTypeKind::Callable,
                    },
                    ty: self.type_id(member.ty)?,
                });
            }
            let family_ty = self
                .store
                .family_type(members)
                .map_err(|error| referential(format!("invalid family type: {error:?}")))?;
            match self.store.get(family_ty) {
                TypeData::Family(id) => Ok(*id),
                _ => Err(referential("family interner did not produce a family form")),
            }
        })();
        self.end(node);
        let id = result?;
        self.families[index] = Some(id);
        Ok(id)
    }

    fn resolve_variant(&mut self, index: usize) -> Result<VariantTypeId, ArtifactError> {
        if let Some(id) = self
            .variants
            .get(index)
            .ok_or_else(|| referential(format!("variant row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Variant(index);
        self.begin(node)?;
        let graph = self.graph;
        let variant = graph
            .variants
            .get(index)
            .ok_or_else(|| referential(format!("variant row {index} is out of bounds")))?;
        let result: Result<VariantTypeId, ArtifactError> = (|| {
            let owner = self.declaration(&variant.owner)?;
            let selector = parse_selector(&variant.selector)?;
            Ok(self.store.intern_variant_identity(VariantId::new(owner, selector)))
        })();
        self.end(node);
        let id = result?;
        self.variants[index] = Some(id);
        Ok(id)
    }

    fn resolve_static_domain(&mut self, index: usize) -> Result<StaticDomainId, ArtifactError> {
        if let Some(id) = self
            .static_domains
            .get(index)
            .ok_or_else(|| referential(format!("static domain row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::StaticDomain(index);
        self.begin(node)?;
        let graph = self.graph;
        let domain = graph
            .static_domains
            .get(index)
            .ok_or_else(|| referential(format!("static domain row {index} is out of bounds")))?;
        let result: Result<StaticDomainId, ArtifactError> = (|| {
            let data = match domain {
                StaticDomainV1::ConstInt => StaticDomainData::ConstInt,
                StaticDomainV1::Nominal { declaration } => StaticDomainData::Nominal {
                    declaration: self.declaration(declaration)?,
                },
                StaticDomainV1::Associated { declaration, arguments } => {
                    let owner = self.declaration(&declaration.owner)?;
                    let declaration = crate::identity::AssociatedStaticDomainDeclarationId::new(owner, declaration.name.clone());
                    let mut converted = self.allocations.vector::<StaticArgument>(arguments.len()).map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(self.static_argument(argument)?);
                    }
                    StaticDomainData::Associated {
                        declaration,
                        owner_arguments: converted.into_boxed_slice(),
                    }
                }
            };
            Ok(self.store.intern_static_domain(data))
        })();
        self.end(node);
        let id = result?;
        self.static_domains[index] = Some(id);
        Ok(id)
    }

    fn resolve_static_constructor(&mut self, index: usize) -> Result<crate::types::id::AlgebraicStaticConstructorId, ArtifactError> {
        if let Some(id) = self
            .static_constructors
            .get(index)
            .ok_or_else(|| referential(format!("static constructor row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::StaticConstructor(index);
        self.begin(node)?;
        let graph = self.graph;
        let constructor = graph
            .static_constructors
            .get(index)
            .ok_or_else(|| referential(format!("static constructor row {index} is out of bounds")))?;
        let result: Result<crate::types::id::AlgebraicStaticConstructorId, ArtifactError> = (|| {
            let domain = self.resolve_static_domain(constructor.domain.0 as usize)?;
            let declaration = self.declaration(&constructor.declaration)?;
            let parameter_kinds = self.resolve_kinds(&constructor.parameter_kinds)?.into_boxed_slice();
            Ok(self
                .store
                .intern_static_constructor(domain, declaration, constructor.case_name.as_str(), parameter_kinds))
        })();
        self.end(node);
        let id = result?;
        self.static_constructors[index] = Some(id);
        Ok(id)
    }

    fn resolve_scoped(&mut self, index: usize) -> Result<crate::types::id::ScopedTypeId, ArtifactError> {
        if let Some(id) = self
            .scoped
            .get(index)
            .ok_or_else(|| referential(format!("scoped type row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Scoped(index);
        self.begin(node)?;
        let graph = self.graph;
        let form = graph
            .scoped
            .get(index)
            .ok_or_else(|| referential(format!("scoped type row {index} is out of bounds")))?;
        let result: Result<crate::types::id::ScopedTypeId, ArtifactError> = (|| {
            let data = match form {
                ScopedTypeV1::Bound { depth, index } => ScopedTypeData::Bound { depth: *depth, index: *index },
                ScopedTypeV1::Free { ty } => ScopedTypeData::Free(self.type_id(*ty)?),
                ScopedTypeV1::Applied { origin, arguments } => {
                    let mut converted = self
                        .allocations
                        .vector::<crate::types::id::ScopedTypeId>(arguments.len())
                        .map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(self.scoped_id(*argument)?);
                    }
                    ScopedTypeData::Applied {
                        origin: self.scoped_id(*origin)?,
                        arguments: converted.into_boxed_slice(),
                    }
                }
                ScopedTypeV1::StaticApplication {
                    definition,
                    arguments,
                    result_kind,
                } => {
                    let mut converted = self
                        .allocations
                        .vector::<crate::types::type_lambda::ScopedStaticArgument>(arguments.len())
                        .map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(crate::types::type_lambda::ScopedStaticArgument::Term(self.scoped_id(*argument)?));
                    }
                    ScopedTypeData::StaticApplication {
                        definition: self.declaration(definition)?,
                        arguments: converted.into_boxed_slice(),
                        result_kind: self.kind_id(*result_kind)?,
                    }
                }
                ScopedTypeV1::StaticApplicationArgs {
                    definition,
                    arguments,
                    result_kind,
                } => {
                    let mut converted = self
                        .allocations
                        .vector::<crate::types::type_lambda::ScopedStaticArgument>(arguments.len())
                        .map_err(ArtifactError::Allocation)?;
                    for argument in arguments {
                        converted.push(match argument {
                            wire::ScopedStaticArgumentV1::Term { ty } => crate::types::type_lambda::ScopedStaticArgument::Term(self.scoped_id(*ty)?),
                            wire::ScopedStaticArgumentV1::RecordRow { row } => crate::types::type_lambda::ScopedStaticArgument::RecordRow(self.row_id(*row)?),
                            wire::ScopedStaticArgumentV1::DynamicType => crate::types::type_lambda::ScopedStaticArgument::DynamicType,
                            wire::ScopedStaticArgumentV1::Value { value } => {
                                crate::types::type_lambda::ScopedStaticArgument::Value(self.resolve_value(value.0 as usize)?.value_id())
                            }
                        });
                    }
                    ScopedTypeData::StaticApplication {
                        definition: self.declaration(definition)?,
                        arguments: converted.into_boxed_slice(),
                        result_kind: self.kind_id(*result_kind)?,
                    }
                }
                ScopedTypeV1::Union { members } => ScopedTypeData::Union(self.resolve_scoped_ids(members)?.into_boxed_slice()),
                ScopedTypeV1::Tuple { elements } => ScopedTypeData::Tuple(self.scoped_elements(elements)?.into_boxed_slice()),
                ScopedTypeV1::Record { fields } => ScopedTypeData::Record(self.scoped_fields(fields)?.into_boxed_slice()),
                ScopedTypeV1::OpenRecord { row } => {
                    let (fields, tail) = self.scoped_row(row)?;
                    let tail = match tail {
                        ScopedRecordRowTail::Closed => return Err(referential("open-record form has a closed row tail")),
                        ScopedRecordRowTail::Bound { depth, index } => ScopedRecordTail::Bound { depth, index },
                        ScopedRecordRowTail::FreeParameter(parameter) => ScopedRecordTail::FreeParameter(parameter),
                        ScopedRecordRowTail::Anonymous(remainder) => ScopedRecordTail::Anonymous(remainder),
                        ScopedRecordRowTail::Projection(_) => return Err(referential("open-record form has a projected row tail")),
                    };
                    ScopedTypeData::OpenRecord(ScopedOpenRecord { fields, tail })
                }
                ScopedTypeV1::RecordRow { row } => {
                    let (fields, tail) = self.scoped_row(row)?;
                    ScopedTypeData::RecordRow(ScopedRecordRow { fields, tail })
                }
                ScopedTypeV1::Callable { callable } => {
                    let mut parameters = self
                        .allocations
                        .vector::<ScopedCallableParameter>(callable.parameters.len())
                        .map_err(ArtifactError::Allocation)?;
                    for parameter in &callable.parameters {
                        parameters.push(ScopedCallableParameter {
                            label: parameter.label.as_deref().map(str::to_owned).map(String::into_boxed_str),
                            ty: self.scoped_id(parameter.ty)?,
                            rest: if parameter.rest {
                                return Err(referential("legacy scoped callable has no exact rest mode"));
                            } else {
                                RestMode::None
                            },
                            rest_value: None,
                        });
                    }
                    ScopedTypeData::Callable(ScopedCallableType {
                        parameters: parameters.into_boxed_slice(),
                        return_type: self.scoped_id(callable.result)?,
                    })
                }
                ScopedTypeV1::CallableExact { callable } => {
                    let mut parameters = self
                        .allocations
                        .vector::<ScopedCallableParameter>(callable.parameters.len())
                        .map_err(ArtifactError::Allocation)?;
                    for parameter in &callable.parameters {
                        parameters.push(ScopedCallableParameter {
                            label: parameter.label.as_deref().map(str::to_owned).map(String::into_boxed_str),
                            ty: self.scoped_id(parameter.ty)?,
                            rest: map_rest_mode(parameter.rest.clone()),
                            rest_value: parameter.rest.value_kind(),
                        });
                    }
                    ScopedTypeData::Callable(ScopedCallableType {
                        parameters: parameters.into_boxed_slice(),
                        return_type: self.scoped_id(callable.result)?,
                    })
                }
                ScopedTypeV1::OpenTuple { tuple: pack } => ScopedTypeData::OpenTuple(crate::types::type_lambda::ScopedTupleType {
                    elements: self.scoped_elements(&pack.elements)?.into_boxed_slice(),
                    positional_remainder: self.scoped_remainder(pack.positionals.clone())?,
                    labeled_remainder: self.scoped_remainder(pack.labeled.clone())?,
                }),
                ScopedTypeV1::Pack { pack } => ScopedTypeData::Pack(ScopedPackType {
                    elements: self.scoped_elements(&pack.elements)?.into_boxed_slice(),
                    positional_remainder: self.scoped_remainder(pack.positionals.clone())?,
                    labeled_remainder: self.scoped_remainder(pack.labeled.clone())?,
                }),
                ScopedTypeV1::TypePack { members } => ScopedTypeData::TypePack(self.resolve_scoped_ids(members)?.into_boxed_slice()),
                ScopedTypeV1::OpenTypePack { fixed, remainder } => ScopedTypeData::OpenTypePack {
                    fixed: self.resolve_scoped_ids(fixed)?.into_boxed_slice(),
                    remainder: self.scoped_remainder(remainder.clone())?,
                },
                ScopedTypeV1::LabeledTypePack { members } => {
                    let mut converted = self
                        .allocations
                        .vector::<ScopedLabeledTypePackElement>(members.len())
                        .map_err(ArtifactError::Allocation)?;
                    for member in members {
                        converted.push(ScopedLabeledTypePackElement {
                            label: member.label.as_str().into(),
                            element: self.scoped_id(member.ty)?,
                        });
                    }
                    ScopedTypeData::LabeledTypePack(converted.into_boxed_slice())
                }
                ScopedTypeV1::OpenLabeledTypePack { fixed, remainder } => {
                    let mut converted = self
                        .allocations
                        .vector::<ScopedLabeledTypePackElement>(fixed.len())
                        .map_err(ArtifactError::Allocation)?;
                    for member in fixed {
                        converted.push(ScopedLabeledTypePackElement {
                            label: member.label.as_str().into(),
                            element: self.scoped_id(member.ty)?,
                        });
                    }
                    ScopedTypeData::OpenLabeledTypePack {
                        fixed: converted.into_boxed_slice(),
                        remainder: self.scoped_remainder(remainder.clone())?,
                    }
                }
                ScopedTypeV1::CompleteTypePack { positionals, labeled } => ScopedTypeData::CompleteTypePack {
                    positionals: self.scoped_id(*positionals)?,
                    labeled: self.scoped_id(*labeled)?,
                },
                ScopedTypeV1::TypePackConcat { members } => ScopedTypeData::TypePackConcat(self.resolve_scoped_ids(members)?.into_boxed_slice()),
                ScopedTypeV1::LabeledTypePackConcat { members } => ScopedTypeData::LabeledTypePackConcat(self.resolve_scoped_ids(members)?.into_boxed_slice()),
                ScopedTypeV1::TupleFromPacks { positionals, labeled } => ScopedTypeData::TupleFromPacks {
                    positionals: self.scoped_id(*positionals)?,
                    labeled: self.scoped_id(*labeled)?,
                },
                ScopedTypeV1::PackFromPacks { positionals, labeled } => ScopedTypeData::PackFromPacks {
                    positionals: self.scoped_id(*positionals)?,
                    labeled: self.scoped_id(*labeled)?,
                },
                ScopedTypeV1::CallableFromPacks { positionals, labeled, result } => ScopedTypeData::CallableFromPacks {
                    positionals: self.scoped_id(*positionals)?,
                    labeled: self.scoped_id(*labeled)?,
                    return_type: self.scoped_id(*result)?,
                },
                ScopedTypeV1::PackProjection { subject, lane } => ScopedTypeData::PackProjection {
                    subject: self.scoped_id(*subject)?,
                    lane: match lane {
                        PackLaneV1::Positionals => ScopedPackProjectionLane::Positionals,
                        PackLaneV1::Labeled => ScopedPackProjectionLane::Labeled,
                        PackLaneV1::Complete => ScopedPackProjectionLane::Complete,
                    },
                },
                ScopedTypeV1::TypeMemberProjection { projection } => {
                    let subject = match projection.subject {
                        ScopedProjectionSubjectV1::Type { ty } => ScopedProjectionSubject::Type(self.scoped_id(ty)?),
                        ScopedProjectionSubjectV1::RecordRow { row } => ScopedProjectionSubject::RecordRow(self.scoped_id(row)?),
                    };
                    let mut arguments = Vec::with_capacity(projection.arguments.len());
                    for argument in &projection.arguments {
                        arguments.push(match argument {
                            ScopedTypeMemberArgumentV1::Type { ty } => ScopedTypeMemberArgument::Type(self.scoped_id(*ty)?),
                            ScopedTypeMemberArgumentV1::ConstInt { decimal } => ScopedTypeMemberArgument::Const(ConstTerm::Int(parse_static_int(decimal)?)),
                            ScopedTypeMemberArgumentV1::SelectorPattern { pattern } => ScopedTypeMemberArgument::Const(ConstTerm::SelectorPattern(
                                crate::types::store::artifact::pattern_argument_in(pattern, self.allocations)?,
                            )),
                            ScopedTypeMemberArgumentV1::RecordRow { row } => ScopedTypeMemberArgument::RecordRow(self.scoped_id(*row)?),
                        });
                    }
                    let arguments = arguments.into_boxed_slice();
                    let selector = map_member_selector(projection.selector.clone());
                    let source_declaration = projection
                        .source
                        .as_ref()
                        .map(|source| {
                            Ok::<_, ArtifactError>(TypeMemberDeclarationId::new(
                                self.declaration(&source.owner)?,
                                if source.selector.as_ref() == "[]" {
                                    TypeMemberSelector::Subscript
                                } else {
                                    TypeMemberSelector::Named(source.selector.clone())
                                },
                            ))
                        })
                        .transpose()?;
                    let result_kind = self.kind_id(projection.result_kind)?;
                    match resolve_scoped_intrinsic_projection_operation(
                        &mut self.store,
                        None,
                        &subject,
                        &selector,
                        &arguments,
                        source_declaration.as_ref(),
                        result_kind,
                    ) {
                        Ok(_) | Err(TypeMemberApplicationError::NotIntrinsic) => {}
                        Err(error) => {
                            return Err(referential(format!("invalid scoped intrinsic type-member projection in artifact: {error:?}")));
                        }
                    }
                    let viewer = projection
                        .viewer
                        .as_ref()
                        .map(|module| {
                            self.owners
                                .module(module)
                                .map_err(|_| referential(format!("unresolved scoped viewer module: {module:?}")))
                        })
                        .transpose()?;
                    ScopedTypeData::TypeMemberProjection(Box::new(ScopedTypeMemberProjection {
                        subject,
                        selector,
                        arguments,
                        source_declaration,
                        viewer,
                        result_kind,
                    }))
                }
                ScopedTypeV1::Surface { row } => ScopedTypeData::Surface(Box::new(self.import_scoped_surface_row(row)?)),
                ScopedTypeV1::SurfaceRow { row } => ScopedTypeData::SurfaceRow(Box::new(self.import_scoped_surface_row(row)?)),
                ScopedTypeV1::RecursiveSurface { row } => ScopedTypeData::RecursiveSurface(Box::new(self.import_scoped_surface_row(row)?)),
                ScopedTypeV1::SurfaceSelf { binder } => ScopedTypeData::SurfaceSelf(*binder),
                ScopedTypeV1::Lambda { lambda } => ScopedTypeData::Lambda(self.resolve_lambda(lambda.0 as usize)?),
            };
            Ok(self.store.arena_mut().intern_scoped(data))
        })();
        self.end(node);
        let id = result?;
        self.scoped[index] = Some(id);
        Ok(id)
    }

    fn import_scoped_surface_row(&mut self, wire: &ScopedSurfaceRowV1) -> Result<ScopedSurfaceRow, ArtifactError> {
        let mut entries = Vec::with_capacity(wire.entries.len());
        for entry in &wire.entries {
            let selector = Selector::try_decode_exact(&entry.selector_encoded).map_err(|_| referential("invalid scoped surface entry selector"))?;
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in &entry.arms {
                arms.push(ScopedSurfaceRouteArm {
                    signature: self.scoped_id(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            entries.push(ScopedSurfaceRowEntry {
                selector,
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut rest_entries = Vec::with_capacity(wire.rest_entries.len());
        for entry in &wire.rest_entries {
            let domain = telos_common::selector::SurfaceRestDomain::try_decode(&entry.pattern_encoded)
                .map_err(|_| referential("invalid scoped surface rest selector pattern"))?;
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in &entry.arms {
                arms.push(ScopedSurfaceRouteArm {
                    signature: self.scoped_id(arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            rest_entries.push(ScopedSurfaceRestEntry {
                domain,
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let tail = match &wire.tail {
            ScopedSurfaceRowTailV1::Closed => ScopedSurfaceRowTail::Closed,
            ScopedSurfaceRowTailV1::Open => ScopedSurfaceRowTail::Open,
            ScopedSurfaceRowTailV1::Bound { depth, index } => ScopedSurfaceRowTail::Bound { depth: *depth, index: *index },
            ScopedSurfaceRowTailV1::Parameter { parameter } => ScopedSurfaceRowTail::FreeParameter(self.parameter_id(*parameter)?),
            ScopedSurfaceRowTailV1::Projection { ty } => ScopedSurfaceRowTail::Projection(self.scoped_id(*ty)?),
        };
        Ok(ScopedSurfaceRow {
            entries: entries.into_boxed_slice(),
            rest_entries: rest_entries.into_boxed_slice(),
            tail,
        })
    }

    fn resolve_scoped_ids(&mut self, ids: &[ArtifactScopedTypeId]) -> Result<Vec<crate::types::id::ScopedTypeId>, ArtifactError> {
        let mut result = self
            .allocations
            .vector::<crate::types::id::ScopedTypeId>(ids.len())
            .map_err(ArtifactError::Allocation)?;
        for id in ids {
            result.push(self.scoped_id(*id)?);
        }
        Ok(result)
    }

    fn scoped_elements(&mut self, elements: &[wire::ScopedElementV1]) -> Result<Vec<ScopedTupleElement>, ArtifactError> {
        let mut result = self
            .allocations
            .vector::<ScopedTupleElement>(elements.len())
            .map_err(ArtifactError::Allocation)?;
        for element in elements {
            result.push(ScopedTupleElement {
                label: element.label.as_deref().map(str::to_owned).map(String::into_boxed_str),
                ty: self.scoped_id(element.ty)?,
            });
        }
        Ok(result)
    }

    fn scoped_fields(&mut self, fields: &[wire::ScopedFieldV1]) -> Result<Vec<ScopedRecordField>, ArtifactError> {
        let mut result = self.allocations.vector::<ScopedRecordField>(fields.len()).map_err(ArtifactError::Allocation)?;
        for field in fields {
            result.push(ScopedRecordField {
                key: self.field_key(&field.key)?,
                ty: self.scoped_id(field.ty)?,
                presence: map_presence(field.presence.clone()),
            });
        }
        Ok(result)
    }

    fn scoped_row(&mut self, row: &wire::ScopedRowV1) -> Result<(Box<[ScopedRecordField]>, ScopedRecordRowTail), ArtifactError> {
        let fields = self.scoped_fields(&row.fields)?.into_boxed_slice();
        let tail = match row.tail.clone() {
            ScopedRowTailV1::Closed => ScopedRecordRowTail::Closed,
            ScopedRowTailV1::Bound { depth, index } => ScopedRecordRowTail::Bound { depth, index },
            ScopedRowTailV1::Parameter { parameter } => ScopedRecordRowTail::FreeParameter(self.parameter_id(parameter)?),
            ScopedRowTailV1::Unconstrained { key_type } => ScopedRecordRowTail::Anonymous(ScopedAnonymousRecordRemainder::Unconstrained {
                key_type: self.scoped_id(key_type)?,
            }),
            ScopedRowTailV1::Typed { key_type, value_type } => ScopedRecordRowTail::Anonymous(ScopedAnonymousRecordRemainder::Typed {
                key_type: self.scoped_id(key_type)?,
                value_type: self.scoped_id(value_type)?,
            }),
            ScopedRowTailV1::Projection { ty } => ScopedRecordRowTail::Projection(self.type_id(ty)?),
        };
        Ok((fields, tail))
    }

    fn scoped_remainder(&mut self, remainder: ScopedRemainderV1) -> Result<ScopedPackRemainder, ArtifactError> {
        Ok(match remainder {
            ScopedRemainderV1::None => ScopedPackRemainder::None,
            ScopedRemainderV1::Unconstrained => ScopedPackRemainder::Unconstrained,
            ScopedRemainderV1::Typed { ty } => ScopedPackRemainder::Typed(self.scoped_id(ty)?),
        })
    }

    fn resolve_lambda(&mut self, index: usize) -> Result<TypeLambdaId, ArtifactError> {
        if let Some(id) = self
            .lambdas
            .get(index)
            .ok_or_else(|| referential(format!("lambda row {index} is out of bounds")))?
        {
            return Ok(*id);
        }
        let node = GraphNode::Lambda(index);
        self.begin(node)?;
        let graph = self.graph;
        let lambda = graph
            .lambdas
            .get(index)
            .ok_or_else(|| referential(format!("lambda row {index} is out of bounds")))?;
        let result: Result<TypeLambdaId, ArtifactError> = (|| {
            if lambda.parameter_kinds.len() != lambda.parameter_modes.len() {
                return Err(referential("lambda parameter kind/mode counts differ"));
            }
            let parameter_kinds = self.resolve_kinds(&lambda.parameter_kinds)?.into_boxed_slice();
            let mut parameter_modes = self
                .allocations
                .vector::<GenericParameterMode>(lambda.parameter_modes.len())
                .map_err(ArtifactError::Allocation)?;
            for mode in &lambda.parameter_modes {
                parameter_modes.push(map_parameter_mode(mode.clone()));
            }
            for (&kind, &mode) in parameter_kinds.iter().zip(parameter_modes.iter()) {
                if !crate::types::parameter::expansion_mode_accepts_kind(mode, kind) {
                    return Err(referential("lambda binder expansion kind mismatch"));
                }
            }
            let body = self.scoped_id(lambda.body)?;
            let result_kind = self.kind_id(lambda.result_kind)?;
            let id = self
                .store
                .arena_mut()
                .intern_lambda_with_modes(parameter_kinds, parameter_modes.into_boxed_slice(), body, result_kind, None);
            Ok(id)
        })();
        self.end(node);
        let id = result?;
        self.lambdas[index] = Some(id);
        Ok(id)
    }

    fn field_key(&self, key: &FieldKeyV1) -> Result<FieldKey, ArtifactError> {
        Ok(match key {
            FieldKeyV1::Symbol { value } => FieldKey::symbol(value.as_str()),
            FieldKeyV1::String { value } => FieldKey::string(value.as_str()),
            FieldKeyV1::Int { decimal } => FieldKey::int(parse_static_int(decimal)?),
            FieldKeyV1::Bool { value } => FieldKey::bool(*value),
        })
    }

    fn callable(&self, reference: &telos_type_meta::identity::StableCallableRef) -> Result<CallableId, ArtifactError> {
        relocate_stable_callable(reference, self.owners)
    }

    fn implementation(&self, reference: &telos_type_meta::identity::StableImplRef) -> Result<ImplId, ArtifactError> {
        relocate_stable_impl(reference, self.owners)
    }

    fn finish(self) -> Result<ReconstructedTypeGraph, ArtifactError> {
        self.store
            .validate_paired_values()
            .map_err(|err| referential(format!("invalid paired static value: {err}")))?;
        fn unwrap<T>(values: Vec<Option<T>>, family: &str) -> Result<Box<[T]>, ArtifactError> {
            let mut result = Vec::with_capacity(values.len());
            for (index, value) in values.into_iter().enumerate() {
                result.push(value.ok_or_else(|| referential(format!("{family} row {index} was not reconstructed")))?);
            }
            Ok(result.into_boxed_slice())
        }
        Ok(ReconstructedTypeGraph {
            store: self.store,
            types: unwrap(self.types, "type")?,
            kinds: unwrap(self.kinds, "kind")?,
            parameters: unwrap(self.parameters, "parameter")?,
            rows: unwrap(self.rows, "record row")?,
            families: unwrap(self.families, "family")?,
            variants: unwrap(self.variants, "variant")?,
            static_domains: unwrap(self.static_domains, "static domain")?,
            static_constructors: unwrap(self.static_constructors, "static constructor")?,
            scoped: unwrap(self.scoped, "scoped type")?,
            lambdas: unwrap(self.lambdas, "lambda")?,
            values: unwrap(
                self.values.into_iter().map(|value| value.map(StaticValueRef::value_id)).collect(),
                "paired value",
            )?,
        })
    }
}

impl PairedValueSource for TypeGraphImporter<'_> {
    fn paired_value(&mut self, id: ArtifactStaticValueId) -> Result<StaticValueRef, ArtifactError> {
        self.resolve_value(id.0 as usize)
    }

    fn paired_type(&mut self, id: ArtifactTypeId) -> Result<TypeId, ArtifactError> {
        self.type_id(id)
    }

    fn paired_declaration(&mut self, reference: &telos_type_meta::identity::StableDeclarationRef) -> Result<DeclarationId, ArtifactError> {
        self.declaration(reference)
    }

    fn paired_module(&mut self, reference: &telos_type_meta::identity::StableModuleRef) -> Result<crate::identity::ModuleId, ArtifactError> {
        self.owners
            .module_parts_with_allocation_budget(&reference.project, &reference.path, self.allocations)
    }

    fn paired_callable(&mut self, reference: &telos_type_meta::identity::StableCallableRef) -> Result<CallableId, ArtifactError> {
        self.owners.callable_with_allocation_budget(reference, self.allocations)
    }

    fn paired_variant(&mut self, reference: &telos_type_meta::identity::StableVariantRef) -> Result<VariantId, ArtifactError> {
        relocate_stable_variant(reference, self.owners)
    }

    fn paired_budget(&mut self) -> &mut AllocationBudget {
        self.allocations
    }

    fn paired_normalize_selector_slots(
        &mut self,
        owner: &DeclarationId,
        components: &mut [(crate::identity::DataComponentId, StaticValueRef)],
    ) -> Result<(), ArtifactError> {
        crate::static_value::artifact::normalize_selector_slots_budgeted(self.store.values_mut(), owner, components, self.allocations)
    }

    fn paired_store(&mut self) -> &mut StaticValueStore {
        self.store.values_mut()
    }
}

pub(crate) fn relocate_stable_variant(
    reference: &telos_type_meta::identity::StableVariantRef,
    owners: &StableOwnerCatalog<'_>,
) -> Result<VariantId, ArtifactError> {
    owners.variant(reference)
}

pub(crate) fn relocate_stable_impl(reference: &telos_type_meta::identity::StableImplRef, owners: &StableOwnerCatalog<'_>) -> Result<ImplId, ArtifactError> {
    owners.implementation(reference)
}

pub(crate) fn relocate_stable_callable(
    reference: &telos_type_meta::identity::StableCallableRef,
    owners: &StableOwnerCatalog<'_>,
) -> Result<CallableId, ArtifactError> {
    owners.callable(reference)
}

fn map_variance(variance: VarianceV1) -> Variance {
    match variance {
        VarianceV1::Covariant => Variance::Covariant,
        VarianceV1::Contravariant => Variance::Contravariant,
        VarianceV1::Invariant => Variance::Invariant,
    }
}

fn map_parameter_mode(mode: ParameterModeV1) -> GenericParameterMode {
    match mode {
        ParameterModeV1::Single => GenericParameterMode::Single,
        ParameterModeV1::PositionalPack => GenericParameterMode::PositionalPack,
        ParameterModeV1::LabeledPack => GenericParameterMode::LabeledPack,
        ParameterModeV1::CompletePack => GenericParameterMode::CompletePack,
    }
}

fn map_rest_mode(mode: wire::RestModeV1) -> RestMode {
    match mode {
        wire::RestModeV1::None => RestMode::None,
        wire::RestModeV1::Positional | wire::RestModeV1::PositionalContract { .. } => RestMode::Positional,
        wire::RestModeV1::Labeled | wire::RestModeV1::LabeledContract { .. } => RestMode::Labeled,
        wire::RestModeV1::Complete | wire::RestModeV1::CompleteContract { .. } => RestMode::Complete,
    }
}

fn map_selector_kind(kind: SelectorKindV1) -> SelectorKind {
    match kind {
        SelectorKindV1::Getter => SelectorKind::Getter,
        SelectorKindV1::Setter => SelectorKind::Setter,
        SelectorKindV1::Method => SelectorKind::Method,
        SelectorKindV1::SubscriptGet => SelectorKind::SubscriptGet,
        SelectorKindV1::SubscriptSet => SelectorKind::SubscriptSet,
    }
}

fn map_selector_slot(slot: &SelectorSlotV1) -> SelectorSlot {
    match slot {
        SelectorSlotV1::Positional => SelectorSlot::Positional,
        SelectorSlotV1::Label { name } => SelectorSlot::Label(name.clone()),
    }
}

fn map_presence(presence: PresenceV1) -> StructuralMemberPresence {
    match presence {
        PresenceV1::Required => StructuralMemberPresence::Required,
        PresenceV1::Optional => StructuralMemberPresence::Optional,
    }
}

fn map_member_selector(selector: TypeMemberSelectorV1) -> TypeMemberSelector {
    match selector {
        TypeMemberSelectorV1::Named { name } if name == "At" => TypeMemberSelector::Subscript,
        TypeMemberSelectorV1::Named { name } => TypeMemberSelector::Named(name.into_boxed_str()),
        TypeMemberSelectorV1::Subscript => TypeMemberSelector::Subscript,
    }
}

pub(crate) fn parse_selector(encoded: &str) -> Result<Selector, ArtifactError> {
    let selector = Selector::decode(encoded);
    if selector.encode() != encoded {
        return Err(referential(format!("noncanonical stable selector: {encoded:?}")));
    }
    Ok(selector)
}

fn parse_static_int(decimal: &str) -> Result<StaticInt, ArtifactError> {
    let value = BigInt::from_str(decimal).map_err(|_| referential(format!("invalid static integer: {decimal:?}")))?;
    if value.to_string() != decimal {
        return Err(referential(format!("noncanonical static integer: {decimal:?}")));
    }
    Ok(StaticInt::new(value))
}

fn referential(message: impl Into<String>) -> ArtifactError {
    ArtifactError::Validation(ValidationError::ReferentialIntegrity(message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_compiler_artifact::semantic::type_store::{
        ArtifactKindId, ArtifactScopedTypeId, ArtifactTypeId, ArtifactTypeLambdaId, KindV1, LambdaV1, ScopedTypeV1, TupleElementV1, TupleRemainderV1,
        TypeEntryV1, TypeGraphV1,
    };

    fn graph(types: Vec<TypeEntryV1>, kinds: Vec<KindV1>, scoped: Vec<ScopedTypeV1>, lambdas: Vec<LambdaV1>) -> TypeGraphV1 {
        TypeGraphV1 {
            types,
            kinds,
            parameters: vec![],
            current_parameters: vec![],
            rows: vec![],
            families: vec![],
            variants: vec![],
            static_domains: vec![],
            static_constructors: vec![],
            scoped,
            lambdas,
            variance_overrides: vec![],
            values: Default::default(),
        }
    }

    #[test]
    fn relocates_forward_type_and_kind_rows_through_nested_lambda() {
        let graph = graph(
            vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::TypeForm { kind: ArtifactKindId(1) },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Lambda {
                        lambda: ArtifactTypeLambdaId(0),
                    },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::Tuple {
                        tuple: wire::TupleV1 {
                            elements: vec![TupleElementV1 {
                                label: None,
                                ty: ArtifactTypeId(0),
                            }],
                            positionals: TupleRemainderV1::None,
                            labeled: TupleRemainderV1::None,
                        },
                    },
                },
            ],
            vec![
                KindV1::Arrow {
                    parameters: vec![ParameterClassifierV1 {
                        mode: BinderModeV1::Single,
                        element: ArtifactTypeId(0),
                    }],
                    result: ArtifactTypeId(0),
                },
                KindV1::Type,
            ],
            vec![ScopedTypeV1::Free { ty: ArtifactTypeId(2) }],
            vec![LambdaV1 {
                parameter_kinds: vec![ArtifactKindId(1)],
                parameter_modes: vec![ParameterModeV1::Single],
                body: ArtifactScopedTypeId(0),
                result_kind: ArtifactKindId(1),
            }],
        );
        let mut budget = AllocationBudget::new(1024 * 1024);
        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let imported = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).unwrap();

        let TypeData::Tuple(tuple) = imported.store.get(imported.types[2]) else {
            panic!("forward tuple row was not reconstructed");
        };
        assert_eq!(tuple.elements[0].ty, imported.types[0]);

        let TypeData::Lambda(lambda_id) = imported.store.get(imported.types[1]) else {
            panic!("lambda row was not reconstructed");
        };
        let lambda = imported.store.arena().get_lambda(*lambda_id);
        assert_eq!(imported.store.get_kind(lambda.parameter_kinds[0]), &KindData::Type);
        assert_eq!(lambda.result_kind, imported.kinds[1]);
        assert!(matches!(imported.store.arena().get_scoped(lambda.body), ScopedTypeData::Free(ty) if *ty == imported.types[2]));
    }

    #[test]
    fn reconstructs_open_static_applications_in_canonical_and_scoped_types() {
        use crate::identity::{DeclarationId, ModuleId};
        use telos_compiler_artifact::semantic::type_store::{BinderModeV1, ParameterClassifierV1, ParameterModeV1};
        use telos_type_meta::identity::StableProjectRef;

        let definition = DeclarationId::new(ModuleId::universe_root(), "Pick".into());
        let stable_definition = crate::metadata::stable_identity::to_stable_declaration(&definition);
        let mut module_world = super::super::identity::empty_owner_inputs().0;
        let StableProjectRef::Builtin { .. } = &stable_definition.module.project else {
            panic!("Universe declaration should have a builtin stable project identity");
        };
        module_world.external_projects.push(stable_definition.module.project.clone());
        let projects = telos_modules::ProjectUniverse::new();
        let owners = StableOwnerCatalog::new(&module_world, &projects).expect("allowed Universe owner");
        let graph = graph(
            vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Unit,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Any,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::StaticApplication {
                        definition: stable_definition.clone(),
                        arguments: vec![ArtifactTypeId(0), ArtifactTypeId(1)],
                        result_kind: ArtifactKindId(0),
                    },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::TypeForm { kind: ArtifactKindId(0) },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::Lambda {
                        lambda: ArtifactTypeLambdaId(0),
                    },
                },
            ],
            vec![
                KindV1::Type,
                KindV1::Arrow {
                    parameters: vec![
                        ParameterClassifierV1 {
                            mode: BinderModeV1::Single,
                            element: ArtifactTypeId(3),
                        },
                        ParameterClassifierV1 {
                            mode: BinderModeV1::Single,
                            element: ArtifactTypeId(3),
                        },
                    ],
                    result: ArtifactTypeId(3),
                },
            ],
            vec![
                ScopedTypeV1::StaticApplication {
                    definition: stable_definition,
                    arguments: vec![ArtifactScopedTypeId(1), ArtifactScopedTypeId(2)],
                    result_kind: ArtifactKindId(0),
                },
                ScopedTypeV1::Bound { depth: 0, index: 0 },
                ScopedTypeV1::Bound { depth: 0, index: 1 },
            ],
            vec![LambdaV1 {
                parameter_kinds: vec![ArtifactKindId(0), ArtifactKindId(0)],
                parameter_modes: vec![ParameterModeV1::Single, ParameterModeV1::Single],
                body: ArtifactScopedTypeId(0),
                result_kind: ArtifactKindId(0),
            }],
        );
        let mut budget = AllocationBudget::new(1024 * 1024);
        let imported = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).expect("static applications import");

        match imported.store.get(imported.types[2]) {
            TypeData::StaticApplication {
                definition: imported_definition,
                arguments,
                result_kind,
            } => {
                assert_eq!(imported_definition, &definition);
                assert_eq!(
                    arguments.as_ref(),
                    &[StaticArgument::Term(imported.types[0]), StaticArgument::Term(imported.types[1])]
                );
                assert_eq!(*result_kind, crate::types::id::KindId::TYPE);
            }
            other => panic!("expected canonical StaticApplication, got {other:?}"),
        }

        let TypeData::Lambda(lambda) = imported.store.get(imported.types[4]) else {
            panic!("expected the type-lambda row");
        };
        let lambda = imported.store.arena().get_lambda(*lambda);
        let first_scoped_argument = imported.scoped[1];
        let second_scoped_argument = imported.scoped[2];
        assert!(matches!(
            imported.store.arena().get_scoped(lambda.body),
            ScopedTypeData::StaticApplication { definition: imported_definition, arguments, result_kind }
                if imported_definition == &definition
                    && arguments.as_ref()
                        == [
                            crate::types::type_lambda::ScopedStaticArgument::Term(first_scoped_argument),
                            crate::types::type_lambda::ScopedStaticArgument::Term(second_scoped_argument),
                        ]
                    && *result_kind == crate::types::id::KindId::TYPE
        ));
    }

    #[test]
    fn open_static_application_survives_export_and_import_in_generic_signature() {
        use crate::identity::{DeclarationId, ModuleId};
        use telos_type_meta::identity::StableProjectRef;

        let definition = DeclarationId::new(ModuleId::universe_root(), "Pick".into());
        let mut source = TypeStore::new();
        let first_parameter = source.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(definition.clone()),
            0,
            "A",
            KindId::TYPE,
        ));
        let second_parameter = source.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(definition.clone()),
            1,
            "B",
            KindId::TYPE,
        ));
        let first_argument = source.parameter_form(first_parameter);
        let second_argument = source.parameter_form(second_parameter);
        source.intern_with_kind(
            TypeData::StaticApplication {
                definition: definition.clone(),
                arguments: vec![StaticArgument::Term(first_argument), StaticArgument::Term(second_argument)].into_boxed_slice(),
                result_kind: KindId::TYPE,
            },
            KindId::TYPE,
        );

        let first_bound = source.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let second_bound = source.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 1 });
        let signature_body = source.arena_mut().intern_scoped(ScopedTypeData::StaticApplication {
            definition: definition.clone(),
            arguments: vec![
                crate::types::type_lambda::ScopedStaticArgument::Term(first_bound),
                crate::types::type_lambda::ScopedStaticArgument::Term(second_bound),
            ]
            .into_boxed_slice(),
            result_kind: KindId::TYPE,
        });
        source.lambda(vec![KindId::TYPE, KindId::TYPE].into_boxed_slice(), signature_body, KindId::TYPE);

        let stable_definition = crate::metadata::stable_identity::to_stable_declaration(&definition);
        let StableProjectRef::Builtin { .. } = &stable_definition.module.project else {
            panic!("Universe declaration should have a builtin stable project identity");
        };
        let mut module_world = super::super::identity::empty_owner_inputs().0;
        module_world.external_projects.push(stable_definition.module.project.clone());
        let projects = telos_modules::ProjectUniverse::new();
        let graph = source
            .project_artifact(&Default::default(), crate::metadata::stable_identity::StableIdentityContext::new(&projects))
            .expect("export open static application");
        let owners = StableOwnerCatalog::new(&module_world, &projects).expect("allowed Universe owner");
        let mut budget = AllocationBudget::new(1024 * 1024);
        let imported = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).expect("import open static application");

        let application_index = graph
            .types
            .iter()
            .position(|entry| {
                matches!(
                    &entry.form,
                    TypeV1::StaticApplication { definition: owner, arguments, .. }
                        if owner == &stable_definition && arguments.len() == 2
                )
            })
            .expect("exported canonical StaticApplication");
        let application = imported.types[application_index];
        let TypeData::StaticApplication {
            definition: imported_definition,
            arguments,
            result_kind,
        } = imported.store.get(application)
        else {
            panic!("expected imported canonical StaticApplication");
        };
        assert_eq!(imported_definition, &definition);
        assert_eq!(*result_kind, KindId::TYPE);
        let parameter_indices = arguments
            .iter()
            .map(|argument| {
                let StaticArgument::Term(argument) = *argument else {
                    panic!("static application argument must remain a term");
                };
                let TypeData::Parameter(parameter) = imported.store.get(argument) else {
                    panic!("static application argument must remain a type parameter");
                };
                let parameter = imported.store.type_parameter(*parameter);
                assert_eq!(parameter.owner, TypeParameterOwner::Declaration(definition.clone()));
                parameter.index
            })
            .collect::<Vec<_>>();
        assert_eq!(parameter_indices, [0, 1], "argument order must survive export/import");

        let signature_index = graph
            .types
            .iter()
            .position(|entry| matches!(&entry.form, TypeV1::Lambda { .. }))
            .expect("exported generic signature lambda");
        let TypeData::Lambda(lambda_id) = imported.store.get(imported.types[signature_index]) else {
            panic!("expected imported generic signature lambda");
        };
        let lambda = imported.store.arena().get_lambda(*lambda_id);
        assert_eq!(lambda.parameter_kinds.as_ref(), &[KindId::TYPE, KindId::TYPE]);
        assert_eq!(lambda.result_kind, KindId::TYPE);
        let ScopedTypeData::StaticApplication {
            definition: imported_definition,
            arguments,
            result_kind,
        } = imported.store.arena().get_scoped(lambda.body)
        else {
            panic!("expected StaticApplication in imported generic signature");
        };
        assert_eq!(imported_definition, &definition);
        assert_eq!(*result_kind, KindId::TYPE);
        assert_eq!(arguments.len(), 2);
        let crate::types::type_lambda::ScopedStaticArgument::Term(arg0) = arguments[0] else {
            panic!("expected scoped term argument 0");
        };
        let crate::types::type_lambda::ScopedStaticArgument::Term(arg1) = arguments[1] else {
            panic!("expected scoped term argument 1");
        };
        assert!(matches!(imported.store.arena().get_scoped(arg0), ScopedTypeData::Bound { depth: 0, index: 0 }));
        assert!(matches!(imported.store.arena().get_scoped(arg1), ScopedTypeData::Bound { depth: 0, index: 1 }));
    }

    #[test]
    fn aggregate_capture_lambdas_round_trip_and_apply_with_distinct_domains() {
        use crate::types::store::LabeledTypePackElement;
        use crate::types::type_lambda::{ScopedLabeledTypePackElement, ScopedOpenRecord, ScopedRecordField, ScopedRecordTail};

        let mut source = TypeStore::new();
        let unit = source.unit();
        let prefix = source.arena_mut().intern_scoped(ScopedTypeData::Free(unit));
        let bound = source.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let positionals = source.arena_mut().intern_scoped(ScopedTypeData::TypePack(Box::new([])));
        let fixed = source
            .arena_mut()
            .intern_scoped(ScopedTypeData::LabeledTypePack(Box::new([ScopedLabeledTypePackElement {
                label: "id".into(),
                element: prefix,
            }])));
        let labeled = source
            .arena_mut()
            .intern_scoped(ScopedTypeData::LabeledTypePackConcat(Box::new([fixed, bound])));
        let ordered_body = source.arena_mut().intern_scoped(ScopedTypeData::TupleFromPacks { positionals, labeled });
        let ordered = source.arena_mut().intern_lambda_with_modes(
            Box::new([KindId::LABELED_TYPE_PACK]),
            Box::new([GenericParameterMode::LabeledPack]),
            ordered_body,
            KindId::TYPE,
            None,
        );
        source.type_lambda(ordered);

        let row_body = source.arena_mut().intern_scoped(ScopedTypeData::OpenRecord(ScopedOpenRecord {
            fields: Box::new([ScopedRecordField {
                key: FieldKey::symbol("id"),
                ty: prefix,
                presence: StructuralMemberPresence::Required,
            }]),
            tail: ScopedRecordTail::Bound { depth: 0, index: 0 },
        }));
        let row = source.arena_mut().intern_lambda_with_modes(
            Box::new([KindId::RECORD_ROW]),
            Box::new([GenericParameterMode::LabeledPack]),
            row_body,
            KindId::TYPE,
            None,
        );
        source.type_lambda(row);

        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let graph = source
            .project_artifact(&Default::default(), crate::metadata::stable_identity::StableIdentityContext::new(&projects))
            .expect("export aggregate capture lambdas");
        let mut budget = AllocationBudget::new(1 << 24);
        let imported = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).expect("import aggregate capture lambdas");
        let imported_form = |kind| {
            imported
                .types
                .iter()
                .copied()
                .find(|&ty| {
                    let TypeData::Lambda(lambda) = imported.store.get(ty) else { return false };
                    let lambda = imported.store.arena().get_lambda(*lambda);
                    lambda.parameter_kinds.as_ref() == [kind] && lambda.parameter_modes.as_ref() == [GenericParameterMode::LabeledPack]
                })
                .expect("relocated capture lambda with exact domain and mode")
        };
        let ordered = imported_form(KindId::LABELED_TYPE_PACK);
        let row = imported_form(KindId::RECORD_ROW);
        assert_ne!(ordered, row);
        let mut store = imported.store;
        let unit = store.unit();
        let any = store.any();
        let labeled = |label: &str, element| LabeledTypePackElement { label: label.into(), element };
        let za = store.labeled_type_pack(Box::new([labeled("z", unit), labeled("a", any)])).unwrap();
        let az = store.labeled_type_pack(Box::new([labeled("a", any), labeled("z", unit)])).unwrap();
        let ordered_za = store.apply_type_form(ordered, &[za]).expect("apply imported ordered capture");
        let ordered_az = store.apply_type_form(ordered, &[az]).expect("apply imported reordered capture");
        assert_ne!(ordered_za, ordered_az);
        for (ty, expected) in [(ordered_za, ["id", "z", "a"]), (ordered_az, ["id", "a", "z"])] {
            let TypeData::Tuple(tuple) = store.get(ty) else { panic!("expected tuple") };
            assert_eq!(
                tuple.elements.iter().map(|element| element.label.as_deref().unwrap()).collect::<Vec<_>>(),
                expected
            );
        }

        let z = RecordRowField::symbol_required("z", unit);
        let a = RecordRowField::symbol_required("a", any);
        let za = store.record_row_checked(vec![z.clone(), a.clone()], RecordRowTail::Closed).unwrap();
        let az = store.record_row_checked(vec![a.clone(), z.clone()], RecordRowTail::Closed).unwrap();
        let row_za = store
            .apply_static_form(row, &[StaticArgument::RecordRow(za)])
            .expect("apply imported row capture");
        let row_az = store
            .apply_static_form(row, &[StaticArgument::RecordRow(az)])
            .expect("apply imported reordered row capture");
        let expected = store
            .record_row_type_checked(vec![RecordRowField::symbol_required("id", unit), a, z], RecordRowTail::Closed)
            .unwrap();
        assert_eq!(row_za, expected);
        assert_eq!(row_az, expected);
        assert!(store.apply_static_form(ordered, &[StaticArgument::RecordRow(za)]).is_err());
        assert!(store.apply_type_form(row, &[ordered_za]).is_err());

        // Mode and kind are independently serialized; a re-encoded graph must
        // not be able to smuggle a positional binder over a row domain.
        let mut invalid = graph;
        // The exact wire kind is obtained from the exported row lambda's body,
        // not inferred from the spelling of its expansion operator.
        let scoped = &invalid.scoped;
        let lambda = invalid
            .lambdas
            .iter_mut()
            .find(|lambda| matches!(&scoped[lambda.body.0 as usize], ScopedTypeV1::OpenRecord { .. }))
            .expect("exported row capture lambda");
        lambda.parameter_modes[0] = ParameterModeV1::PositionalPack;
        let mut budget = AllocationBudget::new(1 << 24);
        assert!(reconstruct_type_graph(&invalid, &Default::default(), &owners, &mut budget).is_err());
    }

    #[test]
    fn reconstructs_exact_types_from_the_paired_value_graph() {
        use crate::static_value::StaticValueData;

        // Universe declarations need a populated owner catalog; `exact(n)` needs none.
        let mut source = TypeStore::new();
        let three = source.exact_int(3);
        let four = source.exact_int(4);
        let projects = telos_modules::ProjectUniverse::new();
        let graph = source
            .project_artifact(&Default::default(), crate::metadata::stable_identity::StableIdentityContext::new(&projects))
            .expect("type graph");
        assert_eq!(graph.values.values.len(), 2);

        let mut budget = AllocationBudget::new(1 << 24);
        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let imported = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).unwrap();

        for (ty, expected) in [(three, 3), (four, 4)] {
            let TypeData::Exact(value) = imported.store.get(imported.types[ty.0 as usize]) else {
                panic!("exact({expected}) was not reconstructed");
            };
            assert_eq!(
                imported.store.values().get_value(*value),
                Some(&StaticValueData::Int(StaticInt::Small(expected)))
            );
            assert!(imported.values.contains(value));
        }
    }

    #[test]
    fn rejects_cycles_that_current_type_store_cannot_represent() {
        let graph = graph(
            vec![TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Union {
                    members: vec![ArtifactTypeId(0)],
                },
            }],
            vec![KindV1::Type],
            vec![],
            vec![],
        );
        let mut budget = AllocationBudget::new(1024 * 1024);
        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let error = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).unwrap_err();
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(message)) if message.contains("dependency cycle")));
    }

    #[test]
    fn rejects_scoped_lambda_cycles_before_interning_them() {
        let graph = graph(
            vec![TypeEntryV1 {
                kind: ArtifactKindId(0),
                form: TypeV1::Lambda {
                    lambda: ArtifactTypeLambdaId(0),
                },
            }],
            vec![KindV1::Type],
            vec![ScopedTypeV1::Lambda {
                lambda: ArtifactTypeLambdaId(0),
            }],
            vec![LambdaV1 {
                parameter_kinds: vec![],
                parameter_modes: vec![],
                body: ArtifactScopedTypeId(0),
                result_kind: ArtifactKindId(0),
            }],
        );
        let mut budget = AllocationBudget::new(1024 * 1024);
        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let error = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).unwrap_err();
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(message)) if message.contains("dependency cycle")));
    }

    #[test]
    fn rejects_invalid_tuple_shape_without_panicking() {
        let graph = graph(
            vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Unit,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Tuple {
                        tuple: wire::TupleV1 {
                            elements: vec![
                                TupleElementV1 {
                                    label: Some("x".into()),
                                    ty: ArtifactTypeId(0),
                                },
                                TupleElementV1 {
                                    label: Some("x".into()),
                                    ty: ArtifactTypeId(0),
                                },
                            ],
                            positionals: TupleRemainderV1::None,
                            labeled: TupleRemainderV1::None,
                        },
                    },
                },
            ],
            vec![KindV1::Type],
            vec![],
            vec![],
        );
        let mut budget = AllocationBudget::new(1024 * 1024);
        let (world, projects) = super::super::identity::empty_owner_inputs();
        let owners = StableOwnerCatalog::new(&world, &projects).unwrap();
        let error = reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).unwrap_err();
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(message)) if message.contains("duplicate tuple label")));
    }

    #[test]
    fn artifact_import_rejects_type_member_projection_with_forged_intrinsic_source_owner() {
        use crate::identity::{DeclarationId, ModuleId};

        let record_owner = crate::core_surface::StructuralDomainUniverseIds::canonical().record.clone();
        let forged_owner = DeclarationId::new(ModuleId::universe_root(), "FakeRecord".into());
        let ordinary_owner = DeclarationId::new(ModuleId::universe_root(), "Geometry".into());
        let stable_record_owner = crate::metadata::stable_identity::to_stable_declaration(&record_owner);
        let stable_forged_owner = crate::metadata::stable_identity::to_stable_declaration(&forged_owner);

        let mut source = TypeStore::new();
        let int_ty = source.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let concrete_record = source
            .record_row_type_checked(vec![RecordRowField::symbol_required("x", int_ty)], RecordRowTail::Closed)
            .expect("closed concrete record");
        let fields_selector = TypeMemberSelector::named("Fields");
        let valid_fields_source = TypeMemberDeclarationId::new(record_owner.clone(), fields_selector.clone());
        let valid_fields_proj = source.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(concrete_record),
                selector: fields_selector.clone(),
                arguments: Box::new([]),
                source_declaration: Some(valid_fields_source),
                viewer: None,
            },
            KindId::RECORD_ROW,
        );
        let _ = valid_fields_proj;

        // Also include a valid ordinary non-intrinsic projection (`Geometry::Transform`)
        // to ensure ordinary authored projections continue to import cleanly.
        let ordinary_subject = source.nominal_type(ordinary_owner.clone());
        source.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(ordinary_subject),
                selector: TypeMemberSelector::named("Transform"),
                arguments: Box::new([]),
                source_declaration: Some(TypeMemberDeclarationId::new(ordinary_owner, TypeMemberSelector::named("Transform"))),
                viewer: None,
            },
            KindId::TYPE,
        );

        // Also include a valid scoped intrinsic Record::Fields projection inside a TypeLambda.
        let free_record = source.arena_mut().intern_scoped(ScopedTypeData::Free(concrete_record));
        let scoped_fields = source
            .arena_mut()
            .intern_scoped(ScopedTypeData::TypeMemberProjection(Box::new(ScopedTypeMemberProjection {
                subject: ScopedProjectionSubject::Type(free_record),
                selector: fields_selector.clone(),
                arguments: Box::new([]),
                source_declaration: Some(TypeMemberDeclarationId::new(record_owner, fields_selector)),
                viewer: None,
                result_kind: KindId::RECORD_ROW,
            })));
        source.lambda(vec![KindId::TYPE].into_boxed_slice(), scoped_fields, KindId::RECORD_ROW);

        let mut module_world = super::super::identity::empty_owner_inputs().0;
        module_world.external_projects.push(stable_record_owner.module.project.clone());
        let projects = telos_modules::ProjectUniverse::new();
        let graph = source
            .project_artifact(&Default::default(), crate::metadata::stable_identity::StableIdentityContext::new(&projects))
            .expect("export valid projection graph");
        let owners = StableOwnerCatalog::new(&module_world, &projects).expect("allowed Universe owner");
        let mut budget = AllocationBudget::new(1024 * 1024);

        // Untampered export imports cleanly.
        reconstruct_type_graph(&graph, &Default::default(), &owners, &mut budget).expect("valid intrinsic and ordinary projections import");

        // 1. Tamper ordinary TypeV1::TypeMemberProjection: replace only `source.owner`
        // with a different stable declaration.
        let mut forged_ordinary = graph.clone();
        let ordinary_entry = forged_ordinary
            .types
            .iter_mut()
            .find(|entry| {
                matches!(
                    &entry.form,
                    TypeV1::TypeMemberProjection { projection }
                        if projection.source.as_ref().is_some_and(|src| src.owner == stable_record_owner)
                )
            })
            .expect("exported Record::Fields projection node");
        if let TypeV1::TypeMemberProjection { projection } = &mut ordinary_entry.form {
            projection.source.as_mut().expect("source").owner = stable_forged_owner.clone();
        }
        let error = reconstruct_type_graph(&forged_ordinary, &Default::default(), &owners, &mut budget)
            .expect_err("forged intrinsic source owner in TypeV1::TypeMemberProjection must fail closed");
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(_))));

        // 2. Tamper ordinary TypeV1::TypeMemberProjection `result_kind`: must fail closed.
        let mut wrong_kind = graph.clone();
        let type_kind_id = ArtifactKindId(wrong_kind.kinds.iter().position(|k| matches!(k, KindV1::Type)).expect("KindV1::Type") as u32);
        let ordinary_entry = wrong_kind
            .types
            .iter_mut()
            .find(|entry| {
                matches!(
                    &entry.form,
                    TypeV1::TypeMemberProjection { projection }
                        if projection.source.as_ref().is_some_and(|src| src.owner == stable_record_owner)
                )
            })
            .expect("exported Record::Fields projection node");
        ordinary_entry.kind = type_kind_id;
        let error = reconstruct_type_graph(&wrong_kind, &Default::default(), &owners, &mut budget)
            .expect_err("result_kind mismatch in TypeV1::TypeMemberProjection must fail closed");
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(_))));

        // 3. Tamper ScopedTypeV1::TypeMemberProjection: replace only `source.owner`.
        let mut forged_scoped = graph;
        let scoped_entry = forged_scoped
            .scoped
            .iter_mut()
            .find(|entry| {
                matches!(
                    entry,
                    ScopedTypeV1::TypeMemberProjection { projection }
                        if projection.source.as_ref().is_some_and(|src| src.owner == stable_record_owner)
                )
            })
            .expect("exported scoped Record::Fields projection node");
        if let ScopedTypeV1::TypeMemberProjection { projection } = scoped_entry {
            projection.source.as_mut().expect("source").owner = stable_forged_owner;
        }
        let error = reconstruct_type_graph(&forged_scoped, &Default::default(), &owners, &mut budget)
            .expect_err("forged intrinsic source owner in ScopedTypeV1::TypeMemberProjection must fail closed");
        assert!(matches!(error, ArtifactError::Validation(ValidationError::ReferentialIntegrity(_))));
    }
}
