//! Universe-free plan for the shared source-owned `TypeDescriptor` reifier.
//!
//! `TypeDescriptor` is source-owned intrinsic data (`reflect/type_descriptor.telos`).
//! Reifying a published type form therefore has two stages:
//!
//! 1. **Plan** (this module): a pure function from a published type slot to a
//!    [`DescriptorPlan`] or an explicit [`ReifyBlock`]. It needs only the
//!    metadata bundle, so it is testable without a Universe or a VM.
//! 2. **Materialize**: build the Universe data values the plan names. That
//!    stage needs the VM and lives next to the other source-owned data
//!    producers.
//!
//! Method and route signature reification call [`plan_published_slot`] for
//! parameter and return types instead of mapping type nodes themselves.
//!
//! Rules enforced here (`docs/spec/lang/reflection/runtime-typing.md`, section 2):
//!
//! * every exact generic argument is kept, in declaration order, phantom ones
//!   included; nothing is inferred from a runtime class;
//! * no runtime class is created for a generic application;
//! * every [`PublishedTypeSlot`] variant is mapped explicitly, and
//!   [`PublishedTypeSlot::Unavailable`] is never a concrete type;
//! * a form the descriptor cannot express exactly is reported as
//!   [`ReifyBlock::Unsupported`], never approximated.

use telos_type_meta::bundle::SemanticMetadataBundle;
use telos_type_meta::declaration::{
    CallableParameterRoleRef, CallableSemanticRecord, DynamicReasonRef, MetadataUnavailableReason, PublishedTypeSlot, RestContractRef, RestModeRef,
    StaticCallContractRef, UnknownReasonRef,
};
use telos_type_meta::field_key::FieldKeyRef;
use telos_type_meta::generic::{GenericConstraintRef, GenericParameterModeRef, StableTypeParameterOwnerRef, StableTypeParameterRef, VarianceRef};
use telos_type_meta::identity::{StableDeclarationRef, StableProjectRef, StableVariantRef};
use telos_type_meta::kind::{BinderModeRef, KindNode, KindNodeId};
use telos_type_meta::scalar::StaticInt;
use telos_type_meta::static_value::{StaticSequenceFamilyRef, StaticValueNode, StaticValueNodeId};
use telos_type_meta::type_node::{
    AnonymousRecordRemainderRef, CallableTypeRef, RecordFieldRef, StaticArgumentRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode, TypeNodeId,
};

/// Maximum nesting the planner follows before reporting [`ReifyBlock::TooDeep`].
///
/// Published forms are acyclic, so this only bounds hostile or corrupt bundles.
pub const MAX_PLAN_DEPTH: usize = 128;

/// A reified type, still expressed in stable metadata identities.
///
/// Variants mirror the `TypeDescriptor` cases that a published type form can
/// denote exactly. Materialization maps them one to one onto the Universe data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DescriptorPlan {
    /// `TypeDescriptor.Top`.
    Top,
    /// `TypeDescriptor.Bottom`.
    Bottom,
    /// `TypeDescriptor.Applied`: a nominal head and every exact argument, in declaration order.
    Applied {
        /// Declaration that owns the nominal head.
        head: StableDeclarationRef,
        /// Exact generic arguments in declaration order, phantom arguments included.
        arguments: Vec<DescriptorPlan>,
    },
    /// `TypeDescriptor.Existential`: a trait used as a type, with its exact arguments.
    Existential {
        /// Trait declaration.
        head: StableDeclarationRef,
        /// Exact trait arguments in declaration order.
        arguments: Vec<DescriptorPlan>,
    },
    /// `TypeDescriptor.Variant`: one exact case of an algebraic sum.
    Variant {
        /// Exact enclosing sum type, including generic arguments.
        sum: Box<DescriptorPlan>,
        /// Canonical encoded exact selector identifying the case.
        selector: Box<str>,
    },
    /// `TypeDescriptor.Tuple`; `Unit` is the empty closed tuple.
    Tuple(TupleShapePlan<DescriptorPlan>),
    /// `TypeDescriptor.Record`.
    Record {
        /// Fields in published order.
        fields: Vec<RecordFieldPlan>,
        /// Whether further fields may exist.
        tail: RowTailPlan,
    },
    /// `TypeDescriptor.Callable` with only plain positional and labeled parameters.
    Callable(CallablePlan),
    /// `TypeDescriptor.Union`, members in published order.
    Union(Vec<DescriptorPlan>),
    /// `TypeDescriptor.Intersection`, members in published order.
    Intersection(Vec<DescriptorPlan>),
    /// `TypeDescriptor.Singleton` of an exact static value.
    Singleton(StaticValuePlan),
    /// `TypeDescriptor.Meta`: the metaclass type `Meta<C>` of an instance type.
    Meta(Box<DescriptorPlan>),
    /// `TypeDescriptor.Parameter` of a declaration-owned type parameter.
    Parameter {
        /// Declaration that owns the parameter.
        owner: StableDeclarationRef,
        /// Declaration-order index of the parameter.
        index: u32,
    },
    /// `TypeDescriptor.Parameter` of a canonical callable binder.
    BinderParameter {
        /// Binder depth. Callable signatures materialized here use depth zero;
        /// the field keeps nested-binder identity explicit for future forms.
        depth: u32,
        /// Parameter index within the binder.
        index: u32,
    },
}

/// Canonical, pool-independent static value used by `TypeDescriptor.Singleton`.
///
/// Pool-local value-node IDs are eliminated while planning so a descriptor can
/// be materialized after arbitrary package pools have been installed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticValuePlan {
    Unit,
    Bool(bool),
    Char(char),
    Int(StaticInt),
    FloatBits(u64),
    String(Box<str>),
    Symbol(Box<str>),
    Tuple(Vec<StaticValuePlan>),
    LabeledTuple {
        positionals: Vec<StaticValuePlan>,
        labeled: Vec<(Box<str>, StaticValuePlan)>,
    },
    Sequence {
        family: StaticSequenceFamilyRef,
        elements: Vec<StaticValuePlan>,
    },
    Record(Vec<(FieldKeyRef, StaticValuePlan)>),
    Pack {
        positionals: Vec<StaticValuePlan>,
        labeled: Vec<(Box<str>, StaticValuePlan)>,
    },
    Variant {
        variant: StableVariantRef,
        fields: Vec<(u32, StaticValuePlan)>,
    },
    SelectorPattern(Box<str>),
}

/// Fixed ordered entries and independent lane tails of a Tuple or Pack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleShapePlan<T> {
    pub elements: Vec<(Option<Box<str>>, T)>,
    pub positional_tail: TupleTailPlan<T>,
    pub labeled_tail: TupleTailPlan<T>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleTailPlan<T> {
    Closed,
    Unconstrained,
    Typed(Box<T>),
}

pub(crate) fn plan_pack_tail<T, E>(
    tail: telos_type_meta::type_node::AnonymousTupleRemainderRef,
    plan: impl FnOnce(TypeNodeId) -> Result<T, E>,
) -> Result<TupleTailPlan<T>, E> {
    use telos_type_meta::type_node::AnonymousTupleRemainderRef::*;
    Ok(match tail {
        None => TupleTailPlan::Closed,
        Unconstrained => TupleTailPlan::Unconstrained,
        Typed(node) => TupleTailPlan::Typed(Box::new(plan(node)?)),
    })
}

/// One field of a [`DescriptorPlan::Record`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordFieldPlan {
    /// Field key.
    pub key: FieldKeyRef,
    /// Field type.
    pub ty: DescriptorPlan,
    /// Whether the field must be present.
    pub presence: PresencePlan,
}

/// Presence of a record field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresencePlan {
    /// The field must be present.
    Required,
    /// The field may be absent.
    Optional,
}

/// Row tail of a [`DescriptorPlan::Record`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowTailPlan {
    /// No further fields.
    Closed,
    /// Unconstrained further fields.
    Open,
}

/// Canonical monomorphic callable type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallablePlan {
    /// Parameters in declaration order.
    pub parameters: Vec<ParameterPlan>,
    /// Result type.
    pub result: Box<DescriptorPlan>,
}

/// One canonical callable parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParameterPlan<T = DescriptorPlan> {
    /// A positional parameter.
    Positional(T),
    /// A labeled parameter.
    Labeled {
        /// External label.
        label: Box<str>,
        /// Parameter type.
        ty: T,
    },
    Rest {
        kind: RestKindPlan,
        contract: RestContractPlan<T>,
    },
}

/// Exact rest roles must come from canonical metadata, never from the
/// operand's type (an element can itself be a Pack).
pub(super) fn plan_structural_rest<T, E: From<ReifyBlock>>(
    mode: Option<telos_type_meta::declaration::RestModeRef>,
    role: Option<telos_type_meta::declaration::RestValueKindRef>,
    label: Option<&str>,
    ty: impl FnOnce() -> Result<T, E>,
) -> Result<ParameterPlan<T>, E> {
    use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
    let blocked = || ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane);
    if label.is_some() {
        return Err(blocked().into());
    }
    let kind = match mode {
        Some(M::Positional) => RestKindPlan::Positional,
        Some(M::Labeled) => RestKindPlan::Labeled,
        Some(M::Complete) => RestKindPlan::Complete,
        _ => return Err(blocked().into()),
    };
    let contract = match role {
        Some(R::Unconstrained) => RestContractPlan::Unconstrained,
        Some(R::Element) => RestContractPlan::Element(ty()?),
        Some(R::Lane) => RestContractPlan::Lane(ty()?),
        None => return Err(blocked().into()),
    };
    Ok(ParameterPlan::Rest { kind, contract })
}

/// Canonical source declaration signature used by method/route reflection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableSignaturePlan {
    pub generics: Vec<GenericParameterPlan>,
    pub parameters: Vec<SignatureParameterPlan>,
    pub result: DescriptorPlan,
    pub is_const: bool,
}

/// One generic binder entry of a callable signature.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenericParameterPlan {
    pub index: u32,
    pub kind: KindPlan,
    pub variance: VariancePlan,
    pub bounds: Vec<BoundPlan>,
}

/// One source-level callable parameter, retaining its semantic role.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SignatureParameterPlan {
    Positional(DescriptorPlan),
    Labeled { label: Box<str>, ty: DescriptorPlan },
    Rest { kind: RestKindPlan, contract: RestContractPlan },
    Assigned(DescriptorPlan),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestKindPlan {
    Positional,
    Labeled,
    Complete,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RestContractPlan<T = DescriptorPlan> {
    Unconstrained,
    Element(T),
    Lane(T),
}

/// Why a published slot or form has no exact `TypeDescriptor`.
///
/// This is an explicit outcome, not an error: callers surface it as an
/// unavailable or dynamic reflection result and must not substitute `Top`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReifyBlock {
    /// The slot is an explicit dynamic boundary.
    Dynamic(DynamicReasonRef),
    /// A generic argument is the dynamic type, which has no descriptor.
    DynamicArgument,
    /// The slot has no known type.
    Unknown(UnknownReasonRef),
    /// Metadata for the slot is not available; this is never a concrete type.
    Unavailable(MetadataUnavailableReason),
    /// The form is well formed but the descriptor cannot express it exactly yet.
    Unsupported(UnsupportedForm),
    /// A type node id is outside the bundle's type table.
    DanglingNode(TypeNodeId),
    /// A static value node id is outside the bundle's value table.
    DanglingStaticValue(StaticValueNodeId),
    /// An application head is not a nominal declaration.
    NonNominalHead(TypeNodeId),
    /// A metaclass application does not have exactly one type argument.
    MalformedMeta(TypeNodeId),
    /// A head declaration has no declaration record in the bundle.
    UndeclaredHead(Box<StableDeclarationRef>),
    /// A generic signature names a type parameter that has no record.
    DanglingParameter(Box<StableTypeParameterRef>),
    /// A kind id is outside the bundle's kind table.
    DanglingKind(KindNodeId),
    /// Nesting exceeded [`MAX_PLAN_DEPTH`].
    TooDeep,
}

/// The reason a well-formed form is not yet reifiable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnsupportedForm {
    /// A tuple element carries a label; `TypeDescriptor.Tuple` is positional only.
    LabeledTupleElement,
    /// A tuple element is optional.
    OptionalTupleElement,
    /// A record row tail that is parameterized or typed.
    TypedRecordTail,
    /// A rest parameter whose collection lane is not exact in this node shape.
    RestParameterLane,
    /// Schema-18 callable parameter role metadata is absent.
    CallableParameterRole,
    /// A rest parameter retained an invalid source contract.
    InvalidRestContract,
    /// Schema-18 declaration-owned callable contract metadata is absent.
    CallableContractUnavailable,
    /// A type parameter owned by a callable or impl, which needs a binder depth.
    NonDeclarationParameter,
    /// A static value or general-row generic argument.
    StaticValueArgument,
    /// A trait head: the bundle does not publish elaborated supertraits yet.
    TraitHead,
    /// A pack-mode generic parameter, whose descriptor needs the pack binder mode.
    PackParameter,
    /// A generic constraint that is not a subtype or conformance bound on one parameter.
    ConstraintShape,
    /// A kind shape the `Kind` descriptor does not cover yet.
    KindShape,
    /// Another node shape the descriptor does not cover yet.
    Node(&'static str),
}

/// Plans the descriptor of one published slot.
///
/// Every [`PublishedTypeSlot`] variant is handled explicitly.
pub fn plan_published_slot(bundle: &SemanticMetadataBundle, slot: &PublishedTypeSlot) -> Result<DescriptorPlan, ReifyBlock> {
    match slot {
        PublishedTypeSlot::Known { form, .. } => plan_type_node(bundle, *form),
        PublishedTypeSlot::Dynamic { reason } => Err(ReifyBlock::Dynamic(*reason)),
        PublishedTypeSlot::Unknown { reason } => Err(ReifyBlock::Unknown(*reason)),
        PublishedTypeSlot::Unavailable { reason } => Err(ReifyBlock::Unavailable(*reason)),
    }
}

/// Plans the descriptor of one type node of `bundle`.
pub(crate) fn plan_static_value_node(bundle: &SemanticMetadataBundle, node: StaticValueNodeId) -> Result<StaticValuePlan, ReifyBlock> {
    Planner { bundle, binder_owner: None }.static_value(node, 0)
}

pub fn plan_type_node(bundle: &SemanticMetadataBundle, node: TypeNodeId) -> Result<DescriptorPlan, ReifyBlock> {
    Planner { bundle, binder_owner: None }.node(node, 0)
}

pub(crate) fn plan_type_node_with_binder(
    bundle: &SemanticMetadataBundle,
    node: TypeNodeId,
    binder_owner: Option<&StableTypeParameterOwnerRef>,
) -> Result<DescriptorPlan, ReifyBlock> {
    Planner { bundle, binder_owner }.node(node, 0)
}

pub(crate) fn plan_rest_lane_type_node_with_binder(
    bundle: &SemanticMetadataBundle,
    node: TypeNodeId,
    binder_owner: Option<&StableTypeParameterOwnerRef>,
) -> Result<DescriptorPlan, ReifyBlock> {
    Planner { bundle, binder_owner }.rest_lane(node, 0)
}

pub(crate) fn plan_kind_node(bundle: &SemanticMetadataBundle, kind: KindNodeId) -> Result<KindPlan, ReifyBlock> {
    Planner { bundle, binder_owner: None }.kind(kind, 0)
}

/// The source-owned descriptor can represent an unconstrained FieldKey
/// remainder as RowTail::Open, but it cannot retain a restricted key domain.
/// Require the exact canonical Universe union, not merely matching names.
pub(crate) fn is_full_record_key_domain(bundle: &SemanticMetadataBundle, node: TypeNodeId) -> bool {
    use telos_semantic::metadata::stable_identity::to_stable_declaration;
    let core = telos_semantic::core_surface::CoreDeclarationIds::default();
    let expected = [core.symbol, core.string, core.int, core.bool_].map(|id| to_stable_declaration(&id));
    let Some(TypeNode::Union(members)) = bundle.types.get(node.0 as usize).map(|entry| &entry.form) else {
        return false;
    };
    members.len() == expected.len()
        && expected.iter().all(|expected| {
            members.iter().any(|member| {
                matches!(
                    bundle.types.get(member.0 as usize).map(|entry| &entry.form),
                    Some(TypeNode::Nominal { declaration }) if declaration == expected
                )
            })
        })
}

struct Planner<'a> {
    bundle: &'a SemanticMetadataBundle,
    /// Active canonical binder whose parameters may appear in planned nodes.
    /// Declaration parameters remain globally identified and do not use this.
    binder_owner: Option<&'a StableTypeParameterOwnerRef>,
}

impl Planner<'_> {
    fn slot(&self, slot: &PublishedTypeSlot) -> Result<DescriptorPlan, ReifyBlock> {
        match slot {
            PublishedTypeSlot::Known { form, .. } => self.node(*form, 0),
            PublishedTypeSlot::Dynamic { reason } => Err(ReifyBlock::Dynamic(*reason)),
            PublishedTypeSlot::Unknown { reason } => Err(ReifyBlock::Unknown(*reason)),
            PublishedTypeSlot::Unavailable { reason } => Err(ReifyBlock::Unavailable(*reason)),
        }
    }

    fn form(&self, id: TypeNodeId) -> Result<&TypeNode, ReifyBlock> {
        self.bundle
            .types
            .get(id.0 as usize)
            .map(|entry| &entry.form)
            .ok_or(ReifyBlock::DanglingNode(id))
    }

    fn kind(&self, id: KindNodeId, depth: usize) -> Result<KindPlan, ReifyBlock> {
        if depth > MAX_PLAN_DEPTH {
            return Err(ReifyBlock::TooDeep);
        }
        let entry = self.bundle.kinds.get(id.0 as usize).ok_or(ReifyBlock::DanglingKind(id))?;
        // Kind positions inside a kind are type nodes that wrap a kind.
        let inner = |node: TypeNodeId| -> Result<KindPlan, ReifyBlock> {
            match self.form(node)? {
                TypeNode::TypeForm(kind) => self.kind(*kind, depth + 1),
                _ => Err(ReifyBlock::Unsupported(UnsupportedForm::KindShape)),
            }
        };
        match &entry.node {
            KindNode::Type => Ok(KindPlan::Type),
            KindNode::Bound { level } => Ok(KindPlan::Bound(*level)),
            KindNode::Row { field } => Ok(KindPlan::Row(Box::new(inner(*field)?))),
            KindNode::Arrow { parameters, result } => Ok(KindPlan::Arrow {
                parameters: parameters
                    .iter()
                    .map(|parameter| {
                        let mode = match parameter.mode {
                            BinderModeRef::Single => BinderPlan::Single,
                            BinderModeRef::Positional => BinderPlan::Positional,
                            BinderModeRef::Labeled => BinderPlan::Labeled,
                            BinderModeRef::Complete => BinderPlan::Complete,
                            BinderModeRef::Fields => BinderPlan::Fields,
                        };
                        Ok((mode, inner(parameter.element)?))
                    })
                    .collect::<Result<Vec<_>, ReifyBlock>>()?,
                result: Box::new(inner(*result)?),
            }),
            _ => Err(ReifyBlock::Unsupported(UnsupportedForm::KindShape)),
        }
    }

    fn is_trait(&self, declaration: &StableDeclarationRef) -> bool {
        self.bundle
            .declarations
            .iter()
            .find(|record| &record.declaration == declaration)
            .is_some_and(|record| record.flags.is_trait)
    }

    fn nominal_head(&self, declaration: &StableDeclarationRef, arguments: Vec<DescriptorPlan>) -> DescriptorPlan {
        if self.is_trait(declaration) {
            DescriptorPlan::Existential {
                head: declaration.clone(),
                arguments,
            }
        } else {
            DescriptorPlan::Applied {
                head: declaration.clone(),
                arguments,
            }
        }
    }

    fn node(&self, id: TypeNodeId, depth: usize) -> Result<DescriptorPlan, ReifyBlock> {
        if depth > MAX_PLAN_DEPTH {
            return Err(ReifyBlock::TooDeep);
        }
        let next = depth + 1;
        match self.form(id)? {
            TypeNode::Never => Ok(DescriptorPlan::Bottom),
            TypeNode::Any => Ok(DescriptorPlan::Top),
            TypeNode::Unit => Ok(DescriptorPlan::Tuple(TupleShapePlan {
                elements: Vec::new(),
                positional_tail: TupleTailPlan::Closed,
                labeled_tail: TupleTailPlan::Closed,
            })),
            TypeNode::ConstInt(value) => Ok(DescriptorPlan::Singleton(StaticValuePlan::Int(value.clone()))),
            TypeNode::Exact(value) => Ok(DescriptorPlan::Singleton(self.static_value(*value, next)?)),
            TypeNode::Nominal { declaration } => Ok(self.nominal_head(declaration, Vec::new())),
            TypeNode::Applied { origin, arguments } => {
                let TypeNode::Nominal { declaration } = self.form(*origin)? else {
                    return Err(ReifyBlock::NonNominalHead(*origin));
                };
                if is_meta_declaration(declaration) {
                    return match arguments.as_ref() {
                        [StaticArgumentRef::Term(instance)] => Ok(DescriptorPlan::Meta(Box::new(self.node(*instance, next)?))),
                        _ => Err(ReifyBlock::MalformedMeta(id)),
                    };
                }
                let arguments = arguments.iter().map(|argument| self.argument(argument, next)).collect::<Result<Vec<_>, _>>()?;
                Ok(self.nominal_head(declaration, arguments))
            }
            TypeNode::Union(members) => members
                .iter()
                .map(|member| self.node(*member, next))
                .collect::<Result<Vec<_>, _>>()
                .map(DescriptorPlan::Union),
            TypeNode::Intersection(members) => members
                .iter()
                .map(|member| self.node(*member, next))
                .collect::<Result<Vec<_>, _>>()
                .map(DescriptorPlan::Intersection),
            TypeNode::ExactCase { variant, enum_type } => Ok(DescriptorPlan::Variant {
                sum: Box::new(self.node(*enum_type, next)?),
                selector: variant.selector.clone(),
            }),
            TypeNode::Tuple(elements) => self.tuple(elements, next),
            TypeNode::OpenTuple(open) => {
                let mut elements = Vec::with_capacity(open.elements.len());
                for entry in &open.elements {
                    if entry.presence != StructuralMemberPresenceRef::Required {
                        return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement));
                    }
                    elements.push((entry.label.clone(), self.node(entry.ty, next)?));
                }
                Ok(DescriptorPlan::Tuple(TupleShapePlan {
                    elements,
                    positional_tail: plan_pack_tail(open.positional_remainder, |id| self.node(id, next))?,
                    labeled_tail: plan_pack_tail(open.labeled_remainder, |id| self.node(id, next))?,
                }))
            }
            TypeNode::Pack(pack) => {
                let mut elements = Vec::with_capacity(pack.elements.len());
                for entry in &pack.elements {
                    if entry.presence != StructuralMemberPresenceRef::Required {
                        return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement));
                    }
                    elements.push((entry.label.clone(), self.node(entry.ty, next)?));
                }
                Ok(DescriptorPlan::Tuple(TupleShapePlan {
                    elements,
                    positional_tail: plan_pack_tail(pack.positional_remainder, |id| self.node(id, next))?,
                    labeled_tail: plan_pack_tail(pack.labeled_remainder, |id| self.node(id, next))?,
                }))
            }
            TypeNode::Record(fields) => Ok(DescriptorPlan::Record {
                fields: self.record_fields(fields, next)?,
                tail: RowTailPlan::Closed,
            }),
            TypeNode::AnonymousRecord(record) => {
                let tail = match record.remainder {
                    AnonymousRecordRemainderRef::Unconstrained => RowTailPlan::Open,
                    AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } if is_full_record_key_domain(self.bundle, key_type) => RowTailPlan::Open,
                    AnonymousRecordRemainderRef::Typed(_)
                    | AnonymousRecordRemainderRef::KeyedUnconstrained { .. }
                    | AnonymousRecordRemainderRef::KeyedTyped { .. } => {
                        return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail));
                    }
                };
                Ok(DescriptorPlan::Record {
                    fields: self.record_fields(&record.fields, next)?,
                    tail,
                })
            }
            TypeNode::OpenRecord(_) => Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail)),
            TypeNode::Callable(callable) => self.callable(callable, next),
            TypeNode::Parameter(parameter) => match &parameter.owner {
                StableTypeParameterOwnerRef::Declaration(owner) => Ok(DescriptorPlan::Parameter {
                    owner: owner.clone(),
                    index: parameter.index,
                }),
                owner if self.binder_owner.is_some_and(|binder| binder == owner) => Ok(DescriptorPlan::BinderParameter {
                    depth: 0,
                    index: parameter.index,
                }),
                StableTypeParameterOwnerRef::Callable(_) | StableTypeParameterOwnerRef::Impl(_) => {
                    Err(ReifyBlock::Unsupported(UnsupportedForm::NonDeclarationParameter))
                }
            },
            other => Err(ReifyBlock::Unsupported(UnsupportedForm::Node(node_shape(other)))),
        }
    }

    /// A lane annotation is reflected as the captured value Pack, not as
    /// a proper type descriptor for a kind-level type-pack term.
    fn rest_lane(&self, id: TypeNodeId, depth: usize) -> Result<DescriptorPlan, ReifyBlock> {
        if depth > MAX_PLAN_DEPTH {
            return Err(ReifyBlock::TooDeep);
        }
        let next = depth + 1;
        let elements = match self.form(id)? {
            TypeNode::TypePack(elements) => elements
                .iter()
                .map(|node| Ok((None, self.node(*node, next)?)))
                .collect::<Result<Vec<_>, ReifyBlock>>()?,
            TypeNode::LabeledTypePack(elements) => elements
                .iter()
                .map(|element| Ok((Some(element.label.clone()), self.node(element.element, next)?)))
                .collect::<Result<Vec<_>, ReifyBlock>>()?,
            TypeNode::CompleteTypePack { positionals, labeled } => {
                let DescriptorPlan::Tuple(mut pos) = self.rest_lane(*positionals, next)? else {
                    return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane));
                };
                let DescriptorPlan::Tuple(lab) = self.rest_lane(*labeled, next)? else {
                    return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane));
                };
                if pos.positional_tail != TupleTailPlan::Closed
                    || pos.labeled_tail != TupleTailPlan::Closed
                    || lab.positional_tail != TupleTailPlan::Closed
                    || lab.labeled_tail != TupleTailPlan::Closed
                    || pos.elements.iter().any(|(label, _)| label.is_some())
                    || lab.elements.iter().any(|(label, _)| label.is_none())
                {
                    return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane));
                }
                pos.elements.extend(lab.elements);
                pos.elements
            }
            _ => return self.node(id, depth),
        };
        Ok(DescriptorPlan::Tuple(TupleShapePlan {
            elements,
            positional_tail: TupleTailPlan::Closed,
            labeled_tail: TupleTailPlan::Closed,
        }))
    }

    fn argument(&self, argument: &StaticArgumentRef, depth: usize) -> Result<DescriptorPlan, ReifyBlock> {
        match argument {
            StaticArgumentRef::Term(term) => self.node(*term, depth),
            StaticArgumentRef::DynamicType => Err(ReifyBlock::DynamicArgument),
            StaticArgumentRef::RecordRow(row) => {
                let tail = match (&row.tail, &row.remainder) {
                    (None, None) => RowTailPlan::Closed,
                    (None, Some(AnonymousRecordRemainderRef::Unconstrained)) => RowTailPlan::Open,
                    (None, Some(AnonymousRecordRemainderRef::KeyedUnconstrained { key_type })) if is_full_record_key_domain(self.bundle, *key_type) => {
                        RowTailPlan::Open
                    }
                    _ => return Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail)),
                };
                Ok(DescriptorPlan::Record {
                    fields: self.record_fields(&row.fields, depth + 1)?,
                    tail,
                })
            }
            StaticArgumentRef::Value(value) => Ok(DescriptorPlan::Singleton(self.static_value(*value, depth + 1)?)),
            StaticArgumentRef::GeneralRecordRow(_) => Err(ReifyBlock::Unsupported(UnsupportedForm::StaticValueArgument)),
        }
    }

    fn static_value(&self, id: StaticValueNodeId, depth: usize) -> Result<StaticValuePlan, ReifyBlock> {
        if depth > MAX_PLAN_DEPTH {
            return Err(ReifyBlock::TooDeep);
        }
        let next = depth + 1;
        let node = self
            .bundle
            .static_values
            .get(id.0 as usize)
            .ok_or(ReifyBlock::DanglingStaticValue(id))?
            .node
            .clone();
        Ok(match node {
            StaticValueNode::Unit => StaticValuePlan::Unit,
            StaticValueNode::Bool(value) => StaticValuePlan::Bool(value),
            StaticValueNode::Char(value) => StaticValuePlan::Char(value),
            StaticValueNode::Int(value) => StaticValuePlan::Int(value),
            StaticValueNode::FloatBits(bits) => StaticValuePlan::FloatBits(bits),
            StaticValueNode::String(value) => StaticValuePlan::String(value),
            StaticValueNode::Symbol(value) => StaticValuePlan::Symbol(value),
            StaticValueNode::Tuple(elements) => {
                StaticValuePlan::Tuple(elements.iter().map(|value| self.static_value(*value, next)).collect::<Result<Vec<_>, _>>()?)
            }
            StaticValueNode::LabeledTuple { positionals, labeled } => StaticValuePlan::LabeledTuple {
                positionals: positionals.iter().map(|value| self.static_value(*value, next)).collect::<Result<Vec<_>, _>>()?,
                labeled: labeled
                    .iter()
                    .map(|(label, value)| Ok((label.clone(), self.static_value(*value, next)?)))
                    .collect::<Result<Vec<_>, ReifyBlock>>()?,
            },
            StaticValueNode::Sequence { family, elements, .. } => StaticValuePlan::Sequence {
                family,
                elements: elements.iter().map(|value| self.static_value(*value, next)).collect::<Result<Vec<_>, _>>()?,
            },
            StaticValueNode::Record(fields) => StaticValuePlan::Record(
                fields
                    .iter()
                    .map(|(key, value)| Ok((key.clone(), self.static_value(*value, next)?)))
                    .collect::<Result<Vec<_>, ReifyBlock>>()?,
            ),
            StaticValueNode::Pack { positionals, labeled } => StaticValuePlan::Pack {
                positionals: positionals.iter().map(|value| self.static_value(*value, next)).collect::<Result<Vec<_>, _>>()?,
                labeled: labeled
                    .iter()
                    .map(|(label, value)| Ok((label.clone(), self.static_value(*value, next)?)))
                    .collect::<Result<Vec<_>, ReifyBlock>>()?,
            },
            StaticValueNode::Variant { variant, fields, .. } => StaticValuePlan::Variant {
                variant,
                fields: fields
                    .iter()
                    .map(|(field, value)| Ok((field.index, self.static_value(*value, next)?)))
                    .collect::<Result<Vec<_>, ReifyBlock>>()?,
            },
            StaticValueNode::SelectorPattern(pattern) => StaticValuePlan::SelectorPattern(pattern),
            StaticValueNode::Type(_) | StaticValueNode::StaticTerm(_) | StaticValueNode::Data { .. } | StaticValueNode::Range(_) => {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::StaticValueArgument));
            }
        })
    }

    fn tuple(&self, elements: &[TupleElementRef], depth: usize) -> Result<DescriptorPlan, ReifyBlock> {
        let mut plans = Vec::with_capacity(elements.len());
        for element in elements {
            if element.presence != StructuralMemberPresenceRef::Required {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement));
            }
            plans.push((element.label.clone(), self.node(element.ty, depth)?));
        }
        Ok(DescriptorPlan::Tuple(TupleShapePlan {
            elements: plans,
            positional_tail: TupleTailPlan::Closed,
            labeled_tail: TupleTailPlan::Closed,
        }))
    }

    fn record_fields(&self, fields: &[RecordFieldRef], depth: usize) -> Result<Vec<RecordFieldPlan>, ReifyBlock> {
        fields
            .iter()
            .map(|field| {
                Ok(RecordFieldPlan {
                    key: field.key.clone(),
                    ty: self.node(field.ty, depth)?,
                    presence: match field.presence {
                        StructuralMemberPresenceRef::Required => PresencePlan::Required,
                        StructuralMemberPresenceRef::Optional => PresencePlan::Optional,
                    },
                })
            })
            .collect()
    }

    fn callable(&self, callable: &CallableTypeRef, depth: usize) -> Result<DescriptorPlan, ReifyBlock> {
        let mut parameters = Vec::with_capacity(callable.parameters.len());
        for parameter in callable.parameters.iter() {
            if parameter.rest {
                parameters.push(plan_structural_rest(
                    parameter.exact_rest_mode(),
                    parameter.rest_value,
                    parameter.label.as_deref(),
                    || self.node(parameter.ty, depth),
                )?);
                continue;
            }
            let ty = self.node(parameter.ty, depth)?;
            parameters.push(match &parameter.label {
                Some(label) => ParameterPlan::Labeled { label: label.clone(), ty },
                None => ParameterPlan::Positional(ty),
            });
        }
        Ok(DescriptorPlan::Callable(CallablePlan {
            parameters,
            result: Box::new(self.node(callable.return_type, depth)?),
        }))
    }
}

/// Declaration-level handle of a nominal head (`TypeConstructor`).
///
/// Planned separately from [`DescriptorPlan`] because a constructor is an
/// interned handle shared by every application of the declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstructorPlan {
    /// Declaration the constructor names.
    pub declaration: StableDeclarationRef,
    /// Declaration name, the last path component.
    pub name: Box<str>,
    /// Runtime-relevant declaration form.
    pub form: FormPlan,
    /// Declared type parameters in source order.
    pub parameters: Vec<TypeParameterPlan>,
}

/// Runtime-relevant form of a nominal declaration. Traits are not planned yet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormPlan {
    /// A class declaration.
    Class {
        /// Whether the class may be inherited from.
        inheritable: bool,
    },
    /// An algebraic data declaration.
    Data,
}

/// One declared type parameter with its kind, variance and bounds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeParameterPlan {
    /// Source spelling.
    pub name: Box<str>,
    /// Kind classifier.
    pub kind: KindPlan,
    /// Declared variance.
    pub variance: VariancePlan,
    /// Normalized upper bounds in constraint order.
    pub bounds: Vec<BoundPlan>,
}

/// Declared variance of a type parameter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VariancePlan {
    /// Preserves the subtype direction.
    Covariant,
    /// Reverses the subtype direction.
    Contravariant,
    /// No direction is implied.
    Invariant,
}

/// How a type-level binder collects its arguments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinderPlan {
    /// One argument.
    Single,
    /// A positional pack.
    Positional,
    /// A labeled pack.
    Labeled,
    /// A complete pack.
    Complete,
    /// A record field pack.
    Fields,
}

/// Kind classifier of a type-level entity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KindPlan {
    /// The kind of proper types.
    Type,
    /// A row kind whose fields have the given classifier.
    Row(Box<KindPlan>),
    /// A type function.
    Arrow {
        /// Binder mode and element classifier of each parameter.
        parameters: Vec<(BinderPlan, KindPlan)>,
        /// Result classifier.
        result: Box<KindPlan>,
    },
    /// An earlier arrow parameter addressed by binder level.
    Bound(u32),
}

/// A normalized upper bound of a type parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoundPlan {
    /// A trait conformance requirement.
    Conforms {
        /// Trait declaration.
        head: StableDeclarationRef,
        /// Exact trait arguments.
        arguments: Vec<DescriptorPlan>,
    },
    /// A subtype upper bound.
    Subtype(DescriptorPlan),
}

/// Plans a declaration-owned callable signature from schema-18 metadata.
///
/// The planner consumes explicit parameter-role metadata; it never infers an
/// assigned lane from selector spelling and never widens an invalid rest
/// contract. Callable-owned type parameters are reified as binder identities.
pub fn plan_callable_signature(bundle: &SemanticMetadataBundle, record: &CallableSemanticRecord) -> Result<CallableSignaturePlan, ReifyBlock> {
    let binder_owner = StableTypeParameterOwnerRef::Callable(record.callable.clone());
    let planner = Planner {
        bundle,
        binder_owner: Some(&binder_owner),
    };

    let mut generics = Vec::new();
    if let Some(signature_id) = record.generic_signature {
        let signature = bundle
            .generic_signatures
            .get(signature_id.0 as usize)
            .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
        if signature.owner != binder_owner {
            return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape));
        }
        for id in signature.parameters.iter() {
            let parameter = bundle
                .parameters
                .iter()
                .find(|candidate| &candidate.id == id)
                .ok_or_else(|| ReifyBlock::DanglingParameter(Box::new(id.clone())))?;
            if parameter.mode != GenericParameterModeRef::Single {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::PackParameter));
            }
            generics.push(GenericParameterPlan {
                index: parameter.id.index,
                kind: planner.kind(parameter.kind, 0)?,
                variance: match parameter.variance {
                    VarianceRef::Covariant => VariancePlan::Covariant,
                    VarianceRef::Contravariant => VariancePlan::Contravariant,
                    VarianceRef::Invariant => VariancePlan::Invariant,
                },
                bounds: Vec::new(),
            });
        }
        for constraint in signature.constraints.iter() {
            let (subject, bound) = match constraint {
                GenericConstraintRef::Subtype { lower, upper } => (*lower, BoundPlan::Subtype(planner.node(*upper, 0)?)),
                GenericConstraintRef::Conforms { subject, trait_application } => (
                    *subject,
                    BoundPlan::Conforms {
                        head: trait_application.declaration.clone(),
                        arguments: trait_application
                            .arguments
                            .iter()
                            .map(|argument| planner.node(*argument, 0))
                            .collect::<Result<Vec<_>, _>>()?,
                    },
                ),
                GenericConstraintRef::Equivalent { .. } => return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape)),
            };
            let TypeNode::Parameter(subject) = planner.form(subject)? else {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape));
            };
            let slot = signature
                .parameters
                .iter()
                .position(|candidate| candidate == subject)
                .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
            generics[slot].bounds.push(bound);
        }
    }

    let mut parameters = Vec::with_capacity(record.parameters.len());
    for parameter in record.parameters.iter() {
        let role = parameter.role.as_ref().ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableParameterRole))?;
        let planned = match role {
            CallableParameterRoleRef::Positional => SignatureParameterPlan::Positional(planner.slot(&parameter.ty)?),
            CallableParameterRoleRef::Labeled => {
                let label = parameter
                    .external_label
                    .clone()
                    .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableParameterRole))?;
                SignatureParameterPlan::Labeled {
                    label,
                    ty: planner.slot(&parameter.ty)?,
                }
            }
            CallableParameterRoleRef::Assigned => SignatureParameterPlan::Assigned(planner.slot(&parameter.ty)?),
            CallableParameterRoleRef::Rest { mode, contract } => {
                let kind = match mode {
                    RestModeRef::Positional => RestKindPlan::Positional,
                    RestModeRef::Labeled => RestKindPlan::Labeled,
                    RestModeRef::Complete => RestKindPlan::Complete,
                    RestModeRef::None | RestModeRef::Anonymous | RestModeRef::Named => {
                        return Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane));
                    }
                };
                let contract = match contract {
                    RestContractRef::Unconstrained => RestContractPlan::Unconstrained,
                    RestContractRef::Element(slot) => RestContractPlan::Element(planner.slot(slot)?),
                    RestContractRef::Lane(node) => RestContractPlan::Lane(planner.rest_lane(*node, 0)?),
                    RestContractRef::Invalid => return Err(ReifyBlock::Unsupported(UnsupportedForm::InvalidRestContract)),
                };
                SignatureParameterPlan::Rest { kind, contract }
            }
        };
        parameters.push(planned);
    }

    let result = planner.slot(
        record
            .declared_return_type
            .as_ref()
            .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableContractUnavailable))?,
    )?;
    let is_const = match record
        .static_call_contract
        .ok_or(ReifyBlock::Unsupported(UnsupportedForm::CallableContractUnavailable))?
    {
        StaticCallContractRef::RuntimeOrdinary => false,
        StaticCallContractRef::DeclaredConst => true,
    };

    Ok(CallableSignaturePlan {
        generics,
        parameters,
        result,
        is_const,
    })
}

/// Plans the `TypeConstructor` of one nominal declaration.
///
/// Fails with an explicit block, never a partial constructor, when the
/// declaration is a trait or carries a kind, parameter or constraint shape the
/// descriptor cannot express exactly.
pub fn plan_constructor(bundle: &SemanticMetadataBundle, declaration: &StableDeclarationRef) -> Result<ConstructorPlan, ReifyBlock> {
    let planner = Planner { bundle, binder_owner: None };
    let record = bundle
        .declarations
        .iter()
        .find(|record| &record.declaration == declaration)
        .ok_or_else(|| ReifyBlock::UndeclaredHead(Box::new(declaration.clone())))?;
    if record.flags.is_trait {
        return Err(ReifyBlock::Unsupported(UnsupportedForm::TraitHead));
    }
    let form = if record.algebraic.is_some() {
        FormPlan::Data
    } else {
        FormPlan::Class {
            inheritable: !record.flags.is_final,
        }
    };
    let mut parameters = Vec::new();
    if let Some(signature) = record.generic_signature {
        let signature = bundle
            .generic_signatures
            .get(signature.0 as usize)
            .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
        for id in signature.parameters.iter() {
            let parameter = bundle
                .parameters
                .iter()
                .find(|record| &record.id == id)
                .ok_or_else(|| ReifyBlock::DanglingParameter(Box::new(id.clone())))?;
            if parameter.mode != GenericParameterModeRef::Single {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::PackParameter));
            }
            parameters.push(TypeParameterPlan {
                name: parameter.name.clone(),
                kind: planner.kind(parameter.kind, 0)?,
                variance: match parameter.variance {
                    VarianceRef::Covariant => VariancePlan::Covariant,
                    VarianceRef::Contravariant => VariancePlan::Contravariant,
                    VarianceRef::Invariant => VariancePlan::Invariant,
                },
                bounds: Vec::new(),
            });
        }
        for constraint in signature.constraints.iter() {
            let (subject, bound) = match constraint {
                GenericConstraintRef::Subtype { lower, upper } => (*lower, BoundPlan::Subtype(planner.node(*upper, 0)?)),
                GenericConstraintRef::Conforms { subject, trait_application } => (
                    *subject,
                    BoundPlan::Conforms {
                        head: trait_application.declaration.clone(),
                        arguments: trait_application
                            .arguments
                            .iter()
                            .map(|argument| planner.node(*argument, 0))
                            .collect::<Result<Vec<_>, _>>()?,
                    },
                ),
                GenericConstraintRef::Equivalent { .. } => return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape)),
            };
            let TypeNode::Parameter(subject) = planner.form(subject)? else {
                return Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape));
            };
            let slot = signature
                .parameters
                .iter()
                .position(|candidate| candidate == subject)
                .ok_or(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape))?;
            parameters[slot].bounds.push(bound);
        }
    }
    Ok(ConstructorPlan {
        declaration: declaration.clone(),
        name: declaration.path.last().cloned().unwrap_or_default(),
        form,
        parameters,
    })
}

/// Whether `declaration` is the Universe metaclass type `Meta` (`universe.type.type`).
fn is_meta_declaration(declaration: &StableDeclarationRef) -> bool {
    matches!(&declaration.module.project, StableProjectRef::Builtin { namespace, .. } if namespace.as_ref() == "universe")
        && declaration.module.path.iter().map(AsRef::as_ref).eq(["type", "type"])
        && declaration.path.iter().map(AsRef::as_ref).eq(["Meta"])
}

fn node_shape(node: &TypeNode) -> &'static str {
    match node {
        TypeNode::StaticData(_) => "StaticData",
        TypeNode::TypeForm(_) => "TypeForm",
        TypeNode::BoundType(_) => "BoundType",
        TypeNode::GeneralRecord(_) => "GeneralRecord",
        TypeNode::SelfType(_) => "SelfType",
        TypeNode::TypeLambda(_) => "TypeLambda",
        TypeNode::Existential { .. } => "Existential",
        TypeNode::AssociatedProjection { .. } => "AssociatedProjection",
        TypeNode::TypePack(_) => "TypePack",
        TypeNode::OpenTypePack { .. } => "OpenTypePack",
        TypeNode::OpenLabeledTypePack { .. } => "OpenLabeledTypePack",
        TypeNode::LabeledTypePack(_) => "LabeledTypePack",
        TypeNode::CompleteTypePack { .. } => "CompleteTypePack",
        TypeNode::TypePackConcat(_) => "TypePackConcat",
        TypeNode::LabeledTypePackConcat(_) => "LabeledTypePackConcat",
        TypeNode::TupleFromPacks { .. } => "TupleFromPacks",
        TypeNode::CallableFromPacks { .. } => "CallableFromPacks",
        TypeNode::TypeMemberProjection(_) => "TypeMemberProjection",
        TypeNode::OpenTuple(_) => "OpenTuple",
        TypeNode::Pack(_) => "Pack",
        TypeNode::PackFromPacks { .. } => "PackFromPacks",
        TypeNode::Exact(_) => "Exact",
        TypeNode::StaticApplication(_) => "StaticApplication",
        TypeNode::Surface(_) => "Surface",
        TypeNode::RecursiveSurface(_) => "RecursiveSurface",
        TypeNode::SurfaceSelf(_) => "SurfaceSelf",
        TypeNode::ExactCase { .. } => "ExactCase",
        // Handled by the planner before this point.
        TypeNode::Never
        | TypeNode::Unit
        | TypeNode::Any
        | TypeNode::ConstInt(_)
        | TypeNode::Nominal { .. }
        | TypeNode::Applied { .. }
        | TypeNode::Union(_)
        | TypeNode::Intersection(_)
        | TypeNode::Tuple(_)
        | TypeNode::Record(_)
        | TypeNode::Callable(_)
        | TypeNode::Parameter(_)
        | TypeNode::OpenRecord(_)
        | TypeNode::AnonymousRecord(_) => "Handled",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_type_meta::declaration::{DeclarationTypeFlags, DeclarationTypeRecord, PublishedTypeAuthority};
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::generic::StableTypeParameterRef;
    use telos_type_meta::header::*;
    use telos_type_meta::identity::StableModuleRef;
    use telos_type_meta::kind::KindNodeId;
    use telos_type_meta::type_node::{AnonymousRecordTypeRef, CallableParamRef, TypeNodeEntry};

    fn header() -> SemanticMetadataHeader {
        SemanticMetadataHeader {
            schema_version: TYPE_METADATA_SCHEMA_VERSION,
            semantic_model_version: SEMANTIC_MODEL_VERSION,
            producer: ProducerIdentity("test".into()),
            producer_version: "1".into(),
            native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
            profile: MetadataProfile::RuntimePublic,
            features: MetadataFeatures::default(),
            identity_scheme: ArtifactIdentityScheme::V1Standard,
            source_fingerprint: Fingerprint128::ZERO,
            interface_fingerprint: Fingerprint128::ZERO,
        }
    }

    fn declaration(module: &[&str], name: &str) -> StableDeclarationRef {
        StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: module.iter().map(|part| (*part).into()).collect(),
            },
            path: Box::new([name.into()]),
        }
    }

    fn record_for(declaration: StableDeclarationRef, is_trait: bool) -> DeclarationTypeRecord {
        DeclarationTypeRecord {
            declaration,
            form: TypeNodeId(0),
            kind: KindNodeId(0),
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            flags: DeclarationTypeFlags {
                is_trait,
                ..DeclarationTypeFlags::default()
            },
            algebraic: None,
            source: None,
        }
    }

    /// Appends nodes in order; the returned bundle indexes them by position.
    struct Fixture {
        types: Vec<TypeNodeEntry>,
        declarations: Vec<DeclarationTypeRecord>,
        kinds: Vec<telos_type_meta::kind::KindNodeEntry>,
        parameters: Vec<telos_type_meta::generic::TypeParameterRecord>,
        signatures: Vec<telos_type_meta::generic::GenericSignatureRecord>,
        static_values: Vec<telos_type_meta::static_value::StaticValueNodeEntry>,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                types: Vec::new(),
                declarations: Vec::new(),
                kinds: Vec::new(),
                parameters: Vec::new(),
                signatures: Vec::new(),
                static_values: Vec::new(),
            }
        }

        fn node(&mut self, form: TypeNode) -> TypeNodeId {
            self.types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            TypeNodeId(self.types.len() as u32 - 1)
        }

        fn nominal(&mut self, declaration: &StableDeclarationRef) -> TypeNodeId {
            self.node(TypeNode::Nominal {
                declaration: declaration.clone(),
            })
        }

        fn value(&mut self, node: StaticValueNode) -> StaticValueNodeId {
            let id = StaticValueNodeId(self.static_values.len() as u32);
            self.static_values.push(telos_type_meta::static_value::StaticValueNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn kind(&mut self, node: KindNode) -> KindNodeId {
            self.kinds.push(telos_type_meta::kind::KindNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            KindNodeId(self.kinds.len() as u32 - 1)
        }

        /// Declares `declaration` with one generic parameter per `(name, kind, variance)`; returns the parameter refs.
        fn generic(&mut self, declaration: &StableDeclarationRef, params: &[(&str, KindNodeId, VarianceRef)]) -> Vec<StableTypeParameterRef> {
            let refs = (0..params.len() as u32)
                .map(|index| StableTypeParameterRef {
                    owner: StableTypeParameterOwnerRef::Declaration(declaration.clone()),
                    index,
                })
                .collect::<Vec<_>>();
            for (id, (name, kind, variance)) in refs.iter().zip(params) {
                self.parameters.push(telos_type_meta::generic::TypeParameterRecord {
                    id: id.clone(),
                    name: (*name).into(),
                    kind: *kind,
                    variance: *variance,
                    mode: GenericParameterModeRef::Single,
                    source: None,
                });
            }
            refs
        }

        fn signature(
            &mut self,
            declaration: &StableDeclarationRef,
            parameters: Vec<StableTypeParameterRef>,
            constraints: Vec<GenericConstraintRef>,
        ) -> telos_type_meta::generic::GenericSignatureRecordId {
            self.signatures.push(telos_type_meta::generic::GenericSignatureRecord {
                owner: StableTypeParameterOwnerRef::Declaration(declaration.clone()),
                parameters: parameters.into_boxed_slice(),
                constraints: constraints.into_boxed_slice(),
            });
            telos_type_meta::generic::GenericSignatureRecordId(self.signatures.len() as u32 - 1)
        }

        fn bundle(self) -> SemanticMetadataBundle {
            SemanticMetadataBundle {
                header: header(),
                kinds: self.kinds.into_boxed_slice(),
                types: self.types.into_boxed_slice(),
                scoped_types: Box::new([]),
                parameters: self.parameters.into_boxed_slice(),
                generic_signatures: self.signatures.into_boxed_slice(),
                declarations: self.declarations.into_boxed_slice(),
                static_domains: Box::new([]),
                static_values: self.static_values.into_boxed_slice(),
                static_constants: Box::new([]),
                static_definitions: Box::new([]),
                aliases: Box::new([]),
                callables: Box::new([]),
                fields: Box::new([]),
                module_roots: Box::new([]),
                runtime_roots: Box::new([]),
                occurrences: Box::new([]),
                extensions: Box::new([]),
            }
        }
    }

    fn known(form: TypeNodeId) -> PublishedTypeSlot {
        PublishedTypeSlot::Known {
            form,
            authority: PublishedTypeAuthority::DeclaredAnnotation,
        }
    }

    fn applied(head: &StableDeclarationRef, arguments: Vec<DescriptorPlan>) -> DescriptorPlan {
        DescriptorPlan::Applied { head: head.clone(), arguments }
    }

    #[test]
    fn every_non_known_slot_is_an_explicit_block_never_a_type() {
        let bundle = Fixture::new().bundle();
        assert_eq!(
            plan_published_slot(
                &bundle,
                &PublishedTypeSlot::Dynamic {
                    reason: DynamicReasonRef::ExplicitEscape
                }
            ),
            Err(ReifyBlock::Dynamic(DynamicReasonRef::ExplicitEscape))
        );
        assert_eq!(
            plan_published_slot(
                &bundle,
                &PublishedTypeSlot::Unknown {
                    reason: UnknownReasonRef::InferenceFailed
                }
            ),
            Err(ReifyBlock::Unknown(UnknownReasonRef::InferenceFailed))
        );
        assert_eq!(
            plan_published_slot(
                &bundle,
                &PublishedTypeSlot::Unavailable {
                    reason: MetadataUnavailableReason::StrippedByProfile
                }
            ),
            Err(ReifyBlock::Unavailable(MetadataUnavailableReason::StrippedByProfile))
        );
    }

    #[test]
    fn dangling_node_is_reported_not_panicked() {
        let bundle = Fixture::new().bundle();
        assert_eq!(
            plan_published_slot(&bundle, &known(TypeNodeId(9))),
            Err(ReifyBlock::DanglingNode(TypeNodeId(9)))
        );
    }

    #[test]
    fn top_bottom_unit_and_const_int() {
        let mut fixture = Fixture::new();
        let any = fixture.node(TypeNode::Any);
        let never = fixture.node(TypeNode::Never);
        let unit = fixture.node(TypeNode::Unit);
        let three = fixture.node(TypeNode::ConstInt(StaticInt::Small(3)));
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, any), Ok(DescriptorPlan::Top));
        assert_eq!(plan_type_node(&bundle, never), Ok(DescriptorPlan::Bottom));
        assert_eq!(
            plan_type_node(&bundle, unit),
            Ok(DescriptorPlan::Tuple(TupleShapePlan {
                elements: Vec::new(),
                positional_tail: TupleTailPlan::Closed,
                labeled_tail: TupleTailPlan::Closed,
            }))
        );
        assert_eq!(
            plan_type_node(&bundle, three),
            Ok(DescriptorPlan::Singleton(StaticValuePlan::Int(StaticInt::Small(3))))
        );
    }

    #[test]
    fn nominal_head_without_arguments_is_applied_with_empty_arguments() {
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let node = fixture.nominal(&int);
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Ok(applied(&int, Vec::new())));
    }

    #[test]
    fn applied_keeps_every_argument_in_declaration_order_including_phantoms() {
        let pair = declaration(&["pair"], "Tagged");
        let int = declaration(&["number"], "Int");
        let string = declaration(&["text"], "String");
        let phantom = declaration(&["tags"], "Meters");
        let mut fixture = Fixture::new();
        let origin = fixture.nominal(&pair);
        let (a, b, c) = (fixture.nominal(&int), fixture.nominal(&string), fixture.nominal(&phantom));
        // `Tagged<Int, Meters, String>`: the middle argument is phantom.
        let node = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(a), StaticArgumentRef::Term(c), StaticArgumentRef::Term(b)]),
        });
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, node),
            Ok(applied(&pair, vec![applied(&int, vec![]), applied(&phantom, vec![]), applied(&string, vec![])]))
        );
    }

    #[test]
    fn nested_application_keeps_nested_arguments() {
        let list = declaration(&["collection"], "List");
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let list_origin = fixture.nominal(&list);
        let int_node = fixture.nominal(&int);
        let inner = fixture.node(TypeNode::Applied {
            origin: list_origin,
            arguments: Box::new([StaticArgumentRef::Term(int_node)]),
        });
        let outer = fixture.node(TypeNode::Applied {
            origin: list_origin,
            arguments: Box::new([StaticArgumentRef::Term(inner)]),
        });
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, outer),
            Ok(applied(&list, vec![applied(&list, vec![applied(&int, vec![])])]))
        );
    }

    #[test]
    fn application_with_a_dynamic_argument_blocks_instead_of_erasing_it() {
        let list = declaration(&["collection"], "List");
        let mut fixture = Fixture::new();
        let origin = fixture.nominal(&list);
        let node = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::DynamicType]),
        });
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Err(ReifyBlock::DynamicArgument));
    }

    #[test]
    fn static_value_argument_becomes_exact_singleton_descriptor() {
        let vector = declaration(&["math"], "Vector");
        let mut fixture = Fixture::new();
        let origin = fixture.nominal(&vector);
        let three = fixture.value(StaticValueNode::Int(StaticInt::Small(3)));
        let node = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Value(three)]),
        });
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, node),
            Ok(applied(&vector, vec![DescriptorPlan::Singleton(StaticValuePlan::Int(StaticInt::Small(3)))]))
        );
    }

    #[test]
    fn labeled_tuple_singleton_plan_preserves_both_ordered_lanes() {
        let mut fixture = Fixture::new();
        let one = fixture.value(StaticValueNode::Int(StaticInt::Small(1)));
        let two = fixture.value(StaticValueNode::Int(StaticInt::Small(2)));
        let three = fixture.value(StaticValueNode::Int(StaticInt::Small(3)));
        let four = fixture.value(StaticValueNode::Int(StaticInt::Small(4)));
        let value = fixture.value(StaticValueNode::LabeledTuple {
            positionals: Box::new([one, two]),
            labeled: Box::new([("x".into(), three), ("y".into(), four)]),
        });
        let node = fixture.node(TypeNode::Exact(value));
        let integer = |value| StaticValuePlan::Int(StaticInt::Small(value));
        assert_eq!(
            plan_type_node(&fixture.bundle(), node),
            Ok(DescriptorPlan::Singleton(StaticValuePlan::LabeledTuple {
                positionals: vec![integer(1), integer(2)],
                labeled: vec![("x".into(), integer(3)), ("y".into(), integer(4))],
            }))
        );
    }

    #[test]
    fn application_head_must_be_nominal() {
        let mut fixture = Fixture::new();
        let head = fixture.node(TypeNode::Any);
        let node = fixture.node(TypeNode::Applied {
            origin: head,
            arguments: Box::new([]),
        });
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Err(ReifyBlock::NonNominalHead(head)));
    }

    #[test]
    fn trait_head_is_existential_and_keeps_arguments() {
        let comparable = declaration(&["order"], "Comparable");
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        fixture.declarations.push(record_for(comparable.clone(), true));
        let origin = fixture.nominal(&comparable);
        let int_node = fixture.nominal(&int);
        let node = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(int_node)]),
        });
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, node),
            Ok(DescriptorPlan::Existential {
                head: comparable,
                arguments: vec![applied(&int, vec![])]
            })
        );
    }

    #[test]
    fn union_preserves_member_order() {
        let int = declaration(&["number"], "Int");
        let string = declaration(&["text"], "String");
        let mut fixture = Fixture::new();
        let (a, b) = (fixture.nominal(&string), fixture.nominal(&int));
        let node = fixture.node(TypeNode::Union(Box::new([a, b])));
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, node),
            Ok(DescriptorPlan::Union(vec![applied(&string, vec![]), applied(&int, vec![])]))
        );
    }

    fn element(ty: TypeNodeId, label: Option<&str>, presence: StructuralMemberPresenceRef) -> TupleElementRef {
        TupleElementRef {
            label: label.map(Into::into),
            ty,
            presence,
        }
    }

    #[test]
    fn positional_tuple_is_reified_and_labeled_or_optional_elements_are_unsupported() {
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let int_node = fixture.nominal(&int);
        let plain = fixture.node(TypeNode::Tuple(Box::new([
            element(int_node, None, StructuralMemberPresenceRef::Required),
            element(int_node, None, StructuralMemberPresenceRef::Required),
        ])));
        let labeled = fixture.node(TypeNode::Tuple(Box::new([element(int_node, Some("x"), StructuralMemberPresenceRef::Required)])));
        let optional = fixture.node(TypeNode::Tuple(Box::new([element(int_node, None, StructuralMemberPresenceRef::Optional)])));
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, plain),
            Ok(DescriptorPlan::Tuple(TupleShapePlan {
                elements: vec![(None, applied(&int, vec![])), (None, applied(&int, vec![]))],
                positional_tail: TupleTailPlan::Closed,
                labeled_tail: TupleTailPlan::Closed,
            }))
        );
        assert_eq!(
            plan_type_node(&bundle, labeled),
            Ok(DescriptorPlan::Tuple(TupleShapePlan {
                elements: vec![(Some("x".into()), applied(&int, vec![]))],
                positional_tail: TupleTailPlan::Closed,
                labeled_tail: TupleTailPlan::Closed,
            }))
        );
        assert_eq!(
            plan_type_node(&bundle, optional),
            Err(ReifyBlock::Unsupported(UnsupportedForm::OptionalTupleElement))
        );
    }

    #[test]
    fn pack_plan_preserves_label_order_and_independent_tails() {
        use telos_type_meta::type_node::{AnonymousTupleRemainderRef as Tail, PackTypeRef};
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let int_node = fixture.nominal(&int);
        let pack = fixture.node(TypeNode::Pack(PackTypeRef {
            elements: Box::new([
                element(int_node, None, StructuralMemberPresenceRef::Required),
                element(int_node, Some("named"), StructuralMemberPresenceRef::Required),
            ]),
            positional_remainder: Tail::Typed(int_node),
            labeled_remainder: Tail::Unconstrained,
        }));
        let bundle = fixture.bundle();
        let ty = applied(&int, vec![]);
        assert_eq!(
            plan_type_node(&bundle, pack),
            Ok(DescriptorPlan::Tuple(TupleShapePlan {
                elements: vec![(None, ty.clone()), (Some("named".into()), ty.clone())],
                positional_tail: TupleTailPlan::Typed(Box::new(ty)),
                labeled_tail: TupleTailPlan::Unconstrained,
            }))
        );
    }

    fn field(name: &str, ty: TypeNodeId, presence: StructuralMemberPresenceRef) -> RecordFieldRef {
        RecordFieldRef {
            key: FieldKeyRef::Symbol(name.into()),
            ty,
            presence,
        }
    }

    #[test]
    fn record_rows_keep_field_order_presence_and_tail() {
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let int_node = fixture.nominal(&int);
        let closed = fixture.node(TypeNode::Record(Box::new([
            field("y", int_node, StructuralMemberPresenceRef::Required),
            field("x", int_node, StructuralMemberPresenceRef::Optional),
        ])));
        let open = fixture.node(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([field("x", int_node, StructuralMemberPresenceRef::Required)]),
            remainder: AnonymousRecordRemainderRef::Unconstrained,
        }));
        let typed = fixture.node(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::Typed(int_node),
        }));
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, closed),
            Ok(DescriptorPlan::Record {
                fields: vec![
                    RecordFieldPlan {
                        key: FieldKeyRef::Symbol("y".into()),
                        ty: applied(&int, vec![]),
                        presence: PresencePlan::Required
                    },
                    RecordFieldPlan {
                        key: FieldKeyRef::Symbol("x".into()),
                        ty: applied(&int, vec![]),
                        presence: PresencePlan::Optional
                    },
                ],
                tail: RowTailPlan::Closed,
            })
        );
        assert!(matches!(
            plan_type_node(&bundle, open),
            Ok(DescriptorPlan::Record { tail: RowTailPlan::Open, .. })
        ));
        assert_eq!(plan_type_node(&bundle, typed), Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail)));
    }

    #[test]
    fn explicit_record_key_domains_do_not_widen_during_descriptor_planning() {
        use telos_semantic::metadata::stable_identity::to_stable_declaration;
        let core = telos_semantic::core_surface::CoreDeclarationIds::default();
        let mut fixture = Fixture::new();
        let keys = [core.symbol, core.string, core.int, core.bool_].map(|id| fixture.nominal(&to_stable_declaration(&id)));
        let full = fixture.node(TypeNode::Union(Box::new(keys)));
        let broad = fixture.node(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedUnconstrained { key_type: full },
        }));
        let narrow = fixture.node(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedUnconstrained { key_type: keys[2] },
        }));
        let bundle = fixture.bundle();
        assert!(matches!(
            plan_type_node(&bundle, broad),
            Ok(DescriptorPlan::Record { tail: RowTailPlan::Open, .. })
        ));
        assert_eq!(plan_type_node(&bundle, narrow), Err(ReifyBlock::Unsupported(UnsupportedForm::TypedRecordTail)));
    }

    #[test]
    fn metaclass_application_is_meta_and_malformed_arity_is_reported() {
        let meta = declaration(&["type", "type"], "Meta");
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let origin = fixture.nominal(&meta);
        let int_node = fixture.nominal(&int);
        let good = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(int_node)]),
        });
        let bad = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([]),
        });
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, good), Ok(DescriptorPlan::Meta(Box::new(applied(&int, vec![])))));
        assert_eq!(plan_type_node(&bundle, bad), Err(ReifyBlock::MalformedMeta(bad)));
    }

    #[test]
    fn a_class_named_meta_elsewhere_is_an_ordinary_nominal() {
        let user_meta = declaration(&["my", "module"], "Meta");
        let mut fixture = Fixture::new();
        let origin = fixture.nominal(&user_meta);
        let node = fixture.node(TypeNode::Applied {
            origin,
            arguments: Box::new([]),
        });
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Ok(applied(&user_meta, Vec::new())));
    }

    #[test]
    fn declaration_parameter_is_reified_and_callable_owned_parameter_is_unsupported() {
        let owner = declaration(&["collection"], "List");
        let mut fixture = Fixture::new();
        let declared = fixture.node(TypeNode::Parameter(StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 1,
        }));
        let callable_owned = fixture.node(TypeNode::Parameter(StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(telos_type_meta::identity::StableCallableRef {
                owner: telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner.clone()),
                side: telos_type_meta::identity::StableDispatchSide::Instance,
                selector: "map(_)".into(),
            }),
            index: 0,
        }));
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, declared), Ok(DescriptorPlan::Parameter { owner, index: 1 }));
        assert_eq!(
            plan_type_node(&bundle, callable_owned),
            Err(ReifyBlock::Unsupported(UnsupportedForm::NonDeclarationParameter))
        );
    }

    #[test]
    fn callable_keeps_parameter_order_labels_and_result_and_rejects_inexact_rest() {
        let int = declaration(&["number"], "Int");
        let string = declaration(&["text"], "String");
        let mut fixture = Fixture::new();
        let (int_node, string_node) = (fixture.nominal(&int), fixture.nominal(&string));
        let plain = fixture.node(TypeNode::Callable(CallableTypeRef {
            parameters: Box::new([
                CallableParamRef {
                    label: None,
                    ty: int_node,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
                CallableParamRef {
                    label: Some("name".into()),
                    ty: string_node,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
            ]),
            return_type: string_node,
        }));
        let rest = fixture.node(TypeNode::Callable(CallableTypeRef {
            parameters: Box::new([CallableParamRef {
                label: None,
                ty: int_node,
                rest: true,
                rest_mode: Some(telos_type_meta::declaration::RestModeRef::Positional),
                rest_value: None,
            }]),
            return_type: int_node,
        }));
        let bundle = fixture.bundle();
        assert_eq!(
            plan_type_node(&bundle, plain),
            Ok(DescriptorPlan::Callable(CallablePlan {
                parameters: vec![
                    ParameterPlan::Positional(applied(&int, vec![])),
                    ParameterPlan::Labeled {
                        label: "name".into(),
                        ty: applied(&string, vec![])
                    },
                ],
                result: Box::new(applied(&string, vec![])),
            }))
        );
        assert_eq!(plan_type_node(&bundle, rest), Err(ReifyBlock::Unsupported(UnsupportedForm::RestParameterLane)));
    }

    #[test]
    fn unsupported_shape_names_itself() {
        let mut fixture = Fixture::new();
        let node = fixture.node(TypeNode::BoundType(0));
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Err(ReifyBlock::Unsupported(UnsupportedForm::Node("BoundType"))));
    }

    #[test]
    fn self_referential_union_stops_at_the_depth_bound() {
        let mut fixture = Fixture::new();
        // Node 0 is a union whose only member is itself; published forms are
        // acyclic, so this models a corrupt bundle.
        let node = fixture.node(TypeNode::Union(Box::new([TypeNodeId(0)])));
        let bundle = fixture.bundle();
        assert_eq!(plan_type_node(&bundle, node), Err(ReifyBlock::TooDeep));
    }

    #[test]
    fn constructor_of_a_plain_class_has_name_form_and_no_parameters() {
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        fixture.declarations.push(record_for(int.clone(), false));
        let mut sealed = record_for(declaration(&["number"], "Float"), false);
        sealed.flags.is_final = true;
        let float = sealed.declaration.clone();
        fixture.declarations.push(sealed);
        let bundle = fixture.bundle();
        assert_eq!(
            plan_constructor(&bundle, &int),
            Ok(ConstructorPlan {
                declaration: int,
                name: "Int".into(),
                form: FormPlan::Class { inheritable: true },
                parameters: vec![]
            })
        );
        assert_eq!(
            plan_constructor(&bundle, &float).map(|plan| plan.form),
            Ok(FormPlan::Class { inheritable: false })
        );
    }

    #[test]
    fn constructor_of_algebraic_declaration_is_data() {
        let option = declaration(&["option"], "Option");
        let mut fixture = Fixture::new();
        let mut record = record_for(option.clone(), false);
        record.algebraic = Some(telos_type_meta::declaration::AlgebraicDeclarationRecord {
            phase: telos_type_meta::declaration::AlgebraicPhaseRef::Runtime,
            shape: telos_type_meta::declaration::AlgebraicShapeRef::Sum,
        });
        fixture.declarations.push(record);
        let bundle = fixture.bundle();
        assert_eq!(plan_constructor(&bundle, &option).map(|plan| plan.form), Ok(FormPlan::Data));
    }

    #[test]
    fn constructor_keeps_parameter_order_kind_variance_and_bounds() {
        let map = declaration(&["collection"], "Map");
        let hashable = declaration(&["hash"], "Hashable");
        let int = declaration(&["number"], "Int");
        let mut fixture = Fixture::new();
        let type_kind = fixture.kind(KindNode::Type);
        let refs = fixture.generic(&map, &[("K", type_kind, VarianceRef::Invariant), ("V", type_kind, VarianceRef::Covariant)]);
        let k_node = fixture.node(TypeNode::Parameter(refs[0].clone()));
        let v_node = fixture.node(TypeNode::Parameter(refs[1].clone()));
        let int_node = fixture.nominal(&int);
        let signature = fixture.signature(
            &map,
            refs,
            vec![
                GenericConstraintRef::Conforms {
                    subject: k_node,
                    trait_application: telos_type_meta::generic::StableTraitApplicationRef {
                        declaration: hashable.clone(),
                        arguments: Box::new([]),
                    },
                },
                GenericConstraintRef::Subtype {
                    lower: v_node,
                    upper: int_node,
                },
            ],
        );
        let mut record = record_for(map.clone(), false);
        record.generic_signature = Some(signature);
        fixture.declarations.push(record);
        let bundle = fixture.bundle();
        let plan = plan_constructor(&bundle, &map).expect("constructor");
        assert_eq!(plan.name.as_ref(), "Map");
        assert_eq!(
            plan.parameters,
            vec![
                TypeParameterPlan {
                    name: "K".into(),
                    kind: KindPlan::Type,
                    variance: VariancePlan::Invariant,
                    bounds: vec![BoundPlan::Conforms {
                        head: hashable,
                        arguments: vec![]
                    }],
                },
                TypeParameterPlan {
                    name: "V".into(),
                    kind: KindPlan::Type,
                    variance: VariancePlan::Covariant,
                    bounds: vec![BoundPlan::Subtype(applied(&int, vec![]))],
                },
            ]
        );
    }

    #[test]
    fn constructor_plans_higher_kinded_parameter_kinds() {
        let functor = declaration(&["functor"], "Wrap");
        let mut fixture = Fixture::new();
        let type_kind = fixture.kind(KindNode::Type);
        let type_form = fixture.node(TypeNode::TypeForm(type_kind));
        let arrow = fixture.kind(KindNode::Arrow {
            parameters: Box::new([telos_type_meta::kind::ParameterNode {
                mode: BinderModeRef::Single,
                element: type_form,
            }]),
            result: type_form,
        });
        let refs = fixture.generic(&functor, &[("F", arrow, VarianceRef::Invariant)]);
        let signature = fixture.signature(&functor, refs, vec![]);
        let mut record = record_for(functor.clone(), false);
        record.generic_signature = Some(signature);
        fixture.declarations.push(record);
        let bundle = fixture.bundle();
        assert_eq!(
            plan_constructor(&bundle, &functor).map(|plan| plan.parameters[0].kind.clone()),
            Ok(KindPlan::Arrow {
                parameters: vec![(BinderPlan::Single, KindPlan::Type)],
                result: Box::new(KindPlan::Type)
            })
        );
    }

    #[test]
    fn constructor_blocks_traits_unknown_heads_and_inexact_constraints() {
        let comparable = declaration(&["order"], "Comparable");
        let missing = declaration(&["nowhere"], "Ghost");
        let eq = declaration(&["eq"], "Same");
        let mut fixture = Fixture::new();
        fixture.declarations.push(record_for(comparable.clone(), true));
        let type_kind = fixture.kind(KindNode::Type);
        let refs = fixture.generic(&eq, &[("T", type_kind, VarianceRef::Invariant)]);
        let t_node = fixture.node(TypeNode::Parameter(refs[0].clone()));
        let signature = fixture.signature(&eq, refs, vec![GenericConstraintRef::Equivalent { left: t_node, right: t_node }]);
        let mut record = record_for(eq.clone(), false);
        record.generic_signature = Some(signature);
        fixture.declarations.push(record);
        let bundle = fixture.bundle();
        assert_eq!(plan_constructor(&bundle, &comparable), Err(ReifyBlock::Unsupported(UnsupportedForm::TraitHead)));
        assert_eq!(plan_constructor(&bundle, &missing), Err(ReifyBlock::UndeclaredHead(Box::new(missing))));
        assert_eq!(plan_constructor(&bundle, &eq), Err(ReifyBlock::Unsupported(UnsupportedForm::ConstraintShape)));
    }
}
