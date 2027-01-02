//! Canonical runtime value-membership relation for compiler-certified type
//! tests (`docs/spec/lang/typing/type-tests.md` §9, §20–22, §29, §31).
//!
//! Compiled `is` executes membership through this module directly. It never
//! dispatches a user-visible selector, so an overriding `is` method cannot
//! change a type-test result. Reflection-facing validation is a separate,
//! capability-checked entry point and shares this relation rather than
//! re-implementing it.

use crate::error::RuntimeError;
use crate::heap::{ClassId, ObjRef, Object, TypingPayload};
use crate::method::MethodRoute;
use crate::typing::environment::{RuntimeTypeEnvironment, RuntimeTypeEnvironmentId, instantiate_ground_type_recipe, instantiate_reified_type_recipe};
use crate::typing::handle::{MetadataPoolId, RuntimeSemanticHandle};
use crate::typing::overlay::RuntimeOverlayTypeNode;
use crate::typing::{RuntimeTypeRecipe, RuntimeTypeRef, inspect, reify, relation};
use crate::value::Value;
use crate::vm::VM;
use num_bigint::BigInt;
use std::collections::{HashMap, HashSet};
use telos_common::selector::{Selector, SelectorPattern};
use telos_modules::ModuleId;
use telos_semantic::field_key::FieldKey;
use telos_semantic::identity::VariantId;
use telos_semantic::metadata::stable_identity::{from_field_key_ref, from_stable_module};
use telos_semantic::scalar::StaticInt;
use telos_type_meta::identity::StableDeclarationRef;
use telos_type_meta::static_value::{StaticSequenceFamilyRef, StaticValueNode, StaticValueNodeId};
use telos_type_meta::type_node::{
    AnonymousRecordRemainderRef, AnonymousTupleRemainderRef, GeneralRecordTailRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode,
};

/// Compiler-certified target template and lexical viewer for reified membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReifiedTypeTestSpec {
    /// Target instantiated in the active frame's type environment.
    pub target: RuntimeTypeRecipe,
    /// Authority for viewer-relative behavioral membership.
    pub viewer: ModuleId,
}

/// Compiler-certified carrier specification shared by runtime-selected `is` /
/// `is not` (`TypeTestRuntime`) and canonical `SubtypeOf<B>.asTest`,
/// `TestOf<B>.admits(_)`, and `TestOf<B>.narrow(_)` operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeTestCarrierSpec {
    /// Checked upper bound `B` instantiated in the active frame's type environment.
    pub bound: RuntimeTypeRecipe,
    /// Checked canonical `TestOf<B>` result classifier recipe for `asTest`,
    /// `None` for `admits`, `narrow`, and runtime-selected `is` / `is not`.
    pub result_carrier: Option<RuntimeTypeRecipe>,
    /// Authority for viewer-relative behavioral membership.
    pub viewer: ModuleId,
}

/// Certified runtime specification for `is` / `is not` involving structural
/// surfaces, surface-bearing compounds, or mixed unions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurfaceTestSpec {
    pub classes: Box<[StableDeclarationRef]>,
    pub reified: Box<[RuntimeTypeRecipe]>,
    pub surfaces: Box<[SurfaceRowSpec]>,
    pub terms: Box<[SurfaceTypeTerm]>,
    pub viewer: ModuleId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRowSpec {
    pub is_recursive: bool,
    pub entries: Box<[SurfaceEntrySpec]>,
    pub rest_entries: Box<[SurfaceRestEntrySpec]>,
    pub closed: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceEntrySpec {
    pub selector: Box<str>,
    pub optional: bool,
    pub arms: Box<[SurfaceArmSpec]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRestEntrySpec {
    pub domain: telos_common::selector::SurfaceRestDomain,
    pub optional: bool,
    pub arms: Box<[SurfaceArmSpec]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceArmSpec {
    pub is_final: bool,
    pub routable: bool,
    pub parameters: Box<[SurfaceParamSpec]>,
    pub return_type: SurfaceTypeTerm,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceParamSpec {
    pub label: Option<Box<str>>,
    pub rest: SurfaceRestMode,
    pub rest_value: Option<telos_type_meta::declaration::RestValueKindRef>,
    pub ty: SurfaceTypeTerm,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceRestMode {
    None,
    Positional,
    Labeled,
    Complete,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceTupleElementSpec {
    pub label: Option<Box<str>>,
    pub ty: SurfaceTypeTerm,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceTupleRemainderSpec {
    None,
    Unconstrained,
    Typed(Box<SurfaceTypeTerm>),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRecordFieldSpec {
    pub key: FieldKey,
    pub ty: SurfaceTypeTerm,
    pub optional: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceRecordTailSpec {
    Closed,
    AnonymousUnconstrained {
        key_type: Box<SurfaceTypeTerm>,
    },
    AnonymousTyped {
        key_type: Box<SurfaceTypeTerm>,
        value_type: Box<SurfaceTypeTerm>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct SurfaceRecordSpec {
    pub fields: Box<[SurfaceRecordFieldSpec]>,
    pub tail: SurfaceRecordTailSpec,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceStaticValueSpec {
    Unit,
    Bool(bool),
    Char(char),
    Int(StaticInt),
    FloatBits(u64),
    String(Box<str>),
    Symbol(Box<str>),
    SelectorPattern(Box<str>),
    Type(Box<SurfaceTypeTerm>),
    Tuple(Box<[SurfaceStaticValueSpec]>),
    Sequence {
        result_type: Box<SurfaceTypeTerm>,
        elements: Box<[SurfaceStaticValueSpec]>,
    },
    Record(Box<[(FieldKey, SurfaceStaticValueSpec)]>),
    Data {
        declaration: StableDeclarationRef,
        result_type: Box<SurfaceTypeTerm>,
        components: Box<[(u32, SurfaceStaticValueSpec)]>,
    },
    Variant {
        variant: telos_type_meta::identity::StableVariantRef,
        result_type: Box<SurfaceTypeTerm>,
        fields: Box<[(u32, SurfaceStaticValueSpec)]>,
    },
    Pack {
        positionals: Box<[SurfaceStaticValueSpec]>,
        labeled: Box<[(Box<str>, SurfaceStaticValueSpec)]>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceStaticArgument {
    Term(SurfaceTypeTerm),
    RecordRow(SurfaceRecordSpec),
    Value(SurfaceStaticValueSpec),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SurfaceTypeTerm {
    Reified(RuntimeTypeRecipe),
    Surface(SurfaceRowSpec),
    RecursiveSelf(u32),
    Applied {
        origin: Box<SurfaceTypeTerm>,
        arguments: Box<[SurfaceStaticArgument]>,
    },
    ExactCase {
        declaration: StableDeclarationRef,
        selector: Box<str>,
        enum_type: Box<SurfaceTypeTerm>,
    },
    Union(Box<[SurfaceTypeTerm]>),
    Tuple {
        elements: Box<[SurfaceTupleElementSpec]>,
        positional_remainder: SurfaceTupleRemainderSpec,
        labeled_remainder: SurfaceTupleRemainderSpec,
    },
    Pack {
        elements: Box<[SurfaceTupleElementSpec]>,
        positional_remainder: SurfaceTupleRemainderSpec,
        labeled_remainder: SurfaceTupleRemainderSpec,
    },
    Record(SurfaceRecordSpec),
    Callable {
        parameters: Box<[SurfaceParamSpec]>,
        return_type: Box<SurfaceTypeTerm>,
    },
}

/// Returns whether `value`'s runtime class is `class` or inherits from it.
///
/// This is complete membership evidence only for a non-generic runtime class
/// declaration, which is the only nominal plan the checker certifies.
pub(crate) fn value_in_class_ancestry(vm: &VM, value: Value, class: ClassId) -> bool {
    let mut current = Some(value.class(vm));
    while let Some(candidate) = current {
        if candidate == class {
            return true;
        }
        current = vm.heap.class(candidate).superclass;
    }
    false
}

/// Runtime membership result for typed reflection filters and type tests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ReflectedMembership {
    Member,
    NotMember,
    /// The runtime has no complete membership plan for this target shape.
    /// Consumers must not turn absence of evidence into a negative answer.
    Unavailable,
}

impl ReflectedMembership {
    fn from_bool(matched: bool) -> Self {
        if matched { Self::Member } else { Self::NotMember }
    }
}

/// The directly decidable, viewer-independent fragment of the membership
/// kernel. Admission and execution consume the same leaf classification.
enum MembershipAtom {
    Any,
    Never,
    Unit,
    ConstInt(BigInt),
    Nominal(Option<ClassId>),
}

impl MembershipAtom {
    fn from_overlay(node: &RuntimeOverlayTypeNode) -> Option<Self> {
        match node {
            RuntimeOverlayTypeNode::Special(name) if &**name == "Any" => Some(Self::Any),
            RuntimeOverlayTypeNode::Special(name) if &**name == "Never" => Some(Self::Never),
            RuntimeOverlayTypeNode::Special(name) if &**name == "Unit" => Some(Self::Unit),
            RuntimeOverlayTypeNode::Nominal { class } => Some(Self::Nominal(Some(*class))),
            _ => None,
        }
    }

    fn from_base(vm: &VM, node: &TypeNode) -> Option<Self> {
        match node {
            TypeNode::Any => Some(Self::Any),
            TypeNode::Never => Some(Self::Never),
            TypeNode::Unit => Some(Self::Unit),
            TypeNode::ConstInt(n) => Some(Self::ConstInt(n.to_bigint())),
            TypeNode::Nominal { declaration } => Some(Self::Nominal(vm.typing_registry.resolve_nominal(declaration))),
            _ => None,
        }
    }

    fn check(&self, vm: &VM, value: Value) -> ReflectedMembership {
        match self {
            Self::Any => ReflectedMembership::Member,
            Self::Never => ReflectedMembership::NotMember,
            Self::Unit => ReflectedMembership::from_bool(value.is_unit()),
            Self::ConstInt(n) => ReflectedMembership::from_bool(value_matches_bigint(vm, value, n)),
            Self::Nominal(Some(class)) if vm.heap.as_class(*class).is_some() => ReflectedMembership::from_bool(value_in_class_ancestry(vm, value, *class)),
            Self::Nominal(_) => ReflectedMembership::Unavailable,
        }
    }

    fn has_evidence(&self, vm: &VM) -> bool {
        match self {
            Self::Nominal(Some(class)) => vm.heap.as_class(*class).is_some(),
            Self::Nominal(None) => false,
            _ => true,
        }
    }
}

fn any_membership<I>(items: I, mut check: impl FnMut(I::Item) -> ReflectedMembership) -> ReflectedMembership
where
    I: IntoIterator,
{
    let mut saw_unavailable = false;
    for item in items {
        match check(item) {
            ReflectedMembership::Member => return ReflectedMembership::Member,
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }
    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::NotMember
    }
}

fn all_membership<I>(items: I, mut check: impl FnMut(I::Item) -> ReflectedMembership) -> ReflectedMembership
where
    I: IntoIterator,
{
    let mut saw_unavailable = false;
    for item in items {
        match check(item) {
            ReflectedMembership::Member => {}
            ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }
    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::Member
    }
}

fn value_matches_bigint(vm: &VM, value: Value, expected: &BigInt) -> bool {
    if let Some(i) = value.as_int() {
        return BigInt::from(i) == *expected;
    }
    value.as_obj().and_then(|id| vm.heap.as_large_int(id)).is_some_and(|actual| actual == expected)
}

/// Overlay indices are local to their typing context. Keep the owner with
/// the denotation until it is consumed by a relation or explicitly relocated.
#[derive(Clone, Copy)]
struct ReifiedValueDenotation {
    ty: RuntimeTypeRef,
    context: Option<ObjRef>,
}

impl ReifiedValueDenotation {
    fn owner(self, vm: &VM) -> Option<&crate::typing::TypingContextData> {
        match self.context {
            None => Some(&vm.runtime_typing_context),
            Some(context) => match vm.heap.try_get(context)? {
                Object::Typing(object) => match &object.payload {
                    TypingPayload::Context(data) => Some(data),
                    _ => None,
                },
                _ => None,
            },
        }
    }
}

fn reified_value_denotation(vm: &mut VM, value: Value) -> Option<ReifiedValueDenotation> {
    let obj_id = value.as_obj()?;
    match vm.heap.try_get(obj_id)? {
        Object::Class(_) => Some(ReifiedValueDenotation {
            ty: inspect::nominal_overlay(&mut vm.runtime_typing_context, obj_id),
            context: None,
        }),
        Object::Typing(typing) => match &typing.payload {
            TypingPayload::Descriptor {
                context,
                handle: RuntimeSemanticHandle::Type(ty),
            } => Some(ReifiedValueDenotation {
                ty: *ty,
                context: Some(*context),
            }),
            TypingPayload::RuntimeDescriptor {
                handle: RuntimeSemanticHandle::Type(ty),
            } => Some(ReifiedValueDenotation { ty: *ty, context: None }),
            _ => None,
        },
        _ => None,
    }
}

fn runtime_type_form_operand(vm: &mut VM, value: Value, operation: &str) -> Result<RuntimeTypeRef, RuntimeError> {
    let value = vm.unwrap_existential(value);
    let actual = reified_value_denotation(vm, value).ok_or_else(|| RuntimeError::Message(format!("{operation} requires a reified type-form value")))?;
    if actual.owner(vm).is_none() || (actual.context.is_some() && matches!(actual.ty, RuntimeTypeRef::Overlay(_))) {
        return Err(RuntimeError::Message(format!("{operation} operand has no VM-owned denotation")));
    }
    instantiate_ground_type_recipe(
        RuntimeTypeRecipe::Closed(actual.ty),
        &RuntimeTypeEnvironment::new(Vec::new()),
        &mut vm.runtime_typing_context,
        &vm.typing_registry,
    )
    .ok_or_else(|| RuntimeError::Message(format!("{operation} operand has no closed denotation")))
}

/// Materialize the checked type-form operand before entering protected code.
/// Only VM descriptors are executable here. Reflection contexts require their
/// own admission and must never supply a context-local overlay to the VM.
pub(crate) fn handler_target(vm: &mut VM, carrier: Value) -> Result<Option<RuntimeTypeRef>, RuntimeError> {
    let Some(object) = carrier.as_obj() else {
        return Err(RuntimeError::Type {
            expected: "handler type",
            found: carrier.type_name(),
        });
    };
    if vm.heap.as_class(object).is_some() {
        return Ok(None);
    }
    if !matches!(vm.heap.try_get(object), Some(Object::Typing(t)) if matches!(t.payload, TypingPayload::RuntimeDescriptor { .. })) {
        return Err(RuntimeError::Type {
            expected: "handler type",
            found: carrier.type_name(),
        });
    }
    let target = runtime_type_form_operand(vm, carrier, "on")?;
    let supported = match target {
        RuntimeTypeRef::Base { pool, node } => vm
            .typing_registry
            .get_pool(pool)
            .and_then(|pool| pool.bundle.types.get(node.0 as usize))
            .is_some_and(|entry| {
                matches!(
                    entry.form,
                    TypeNode::Applied { .. } | TypeNode::ExactCase { .. } | TypeNode::Existential { .. } | TypeNode::Nominal { .. }
                )
            }),
        RuntimeTypeRef::Overlay(id) => matches!(
            vm.runtime_typing_context.overlay.type_node(id),
            Some(RuntimeOverlayTypeNode::Applied { .. } | RuntimeOverlayTypeNode::ExactCase { .. } | RuntimeOverlayTypeNode::Nominal { .. })
        ),
    };
    if !supported {
        return Err(RuntimeError::Message("on requires a nominal type, exact case or dispatchable group".into()));
    }
    Ok(Some(target))
}

pub(crate) fn handler_matches(vm: &mut VM, carrier: Value, target: Option<RuntimeTypeRef>, value: Value, viewer: Option<ObjRef>) -> Result<bool, RuntimeError> {
    if let Some(target) = target {
        let viewer = viewer.map(|module| vm.heap.module(module).id.clone());
        return decided_membership(reflected_value_membership_with_viewer(vm, value, target, viewer.as_ref()));
    }
    let class = carrier
        .as_obj()
        .filter(|id| vm.heap.as_class(*id).is_some())
        .ok_or_else(|| RuntimeError::Internal("lost handler class".into()))?;
    // The transitional root is also the hygienic catch-all for structured raises.
    Ok(class == vm.universe.classes.error_class || value_in_class_ancestry(vm, value, class))
}

/// Compare compiler-certified type-form values by semantic denotation, never by
/// descriptor object identity. Subtyping remains restricted to proper types;
/// equality is kind-aware and therefore also covers closed higher-kinded forms.
pub(crate) fn runtime_type_relation(vm: &mut VM, left: Value, right: Value, operation: crate::bytecode::RuntimeTypeOperation) -> Result<Value, RuntimeError> {
    let left = runtime_type_form_operand(vm, left, "type relation")?;
    let right = runtime_type_form_operand(vm, right, "type relation")?;
    let result = match operation {
        crate::bytecode::RuntimeTypeOperation::Subtype | crate::bytecode::RuntimeTypeOperation::Equivalent => {
            relation::proper_type_relation(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right, operation)
        }
        crate::bytecode::RuntimeTypeOperation::Equal => relation::type_form_equal(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right),
        crate::bytecode::RuntimeTypeOperation::Hash => None,
    };
    result
        .map(Value::bool)
        .ok_or_else(|| RuntimeError::Message("type-form relation is unavailable".into()))
}

/// Hash a compiler-certified reified type-form value through the canonical
/// semantic identity kernel, then project the digest to the ordinary Telos
/// 53-bit hash-code domain.
pub(crate) fn runtime_type_hash(vm: &mut VM, value: Value) -> Result<Value, RuntimeError> {
    let value = runtime_type_form_operand(vm, value, "type-form hash")?;
    relation::type_form_hash(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, value)
        .map(crate::primitive::hash_code)
        .ok_or_else(|| RuntimeError::Message("type-form hash is unavailable".into()))
}

/// Construct the bounded semantic union of two proper-type values.
///
/// Runtime construction delegates to the shared semantic join kernel, so
/// flattened subtype absorption agrees with static evaluation and TypeForm
/// hashing. Context-local overlays are relocated before the relation query.
pub(crate) fn runtime_type_union(vm: &mut VM, left: Value, right: Value) -> Result<Value, RuntimeError> {
    let left = runtime_type_form_operand(vm, left, "type union")?;
    let right = runtime_type_form_operand(vm, right, "type union")?;
    let members = relation::proper_type_union(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right)
        .ok_or_else(|| RuntimeError::Message("type union requires representable closed proper types".into()))?;
    let result = match members.as_ref() {
        [single] => *single,
        [] => return Err(RuntimeError::Internal("normalized type union has no members".into())),
        _ => vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Union(members)),
    };
    let class = vm
        .universe
        .typing_classes
        .get("TypeDescriptor")
        .ok_or_else(|| RuntimeError::Internal("TypeDescriptor is not bootstrapped".into()))?;
    reify::reify_runtime_type_form(&mut vm.runtime_typing_context, result, &vm.typing_registry, &mut vm.heap, class)
        .map_err(|error| RuntimeError::Message(format!("type union reification failed: {error:?}")))
}

/// Construct the bounded semantic intersection of two proper-type values.
///
/// Runtime construction delegates to the shared semantic meet kernel, so
/// hierarchy absorption and conservative unknown handling agree with static
/// evaluation. A non-absorbed meet is represented by a VM-owned intersection
/// overlay and reified as the canonical TypeDescriptor.Intersection value.
pub(crate) fn runtime_type_intersection(vm: &mut VM, left: Value, right: Value) -> Result<Value, RuntimeError> {
    let left = runtime_type_form_operand(vm, left, "type intersection")?;
    let right = runtime_type_form_operand(vm, right, "type intersection")?;
    let members = relation::proper_type_intersection(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right)
        .ok_or_else(|| RuntimeError::Message("type intersection requires representable closed proper types".into()))?;
    let result = match members.as_ref() {
        [single] => *single,
        [] => return Err(RuntimeError::Internal("normalized type intersection has no members".into())),
        _ => vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Intersection(members)),
    };
    let class = vm
        .universe
        .typing_classes
        .get("TypeDescriptor")
        .ok_or_else(|| RuntimeError::Internal("TypeDescriptor is not bootstrapped".into()))?;
    reify::reify_runtime_type_form(&mut vm.runtime_typing_context, result, &vm.typing_registry, &mut vm.heap, class)
        .map_err(|error| RuntimeError::Message(format!("type intersection reification failed: {error:?}")))
}

fn field_key_to_value(vm: &mut VM, key: &FieldKey) -> Value {
    match key {
        FieldKey::Symbol(s) => Value::symbol(vm.interner.intern(s)),
        FieldKey::String(s) => Value::obj(vm.heap.alloc_string((&**s).into())),
        FieldKey::Bool(b) => Value::bool(*b),
        FieldKey::Int(i) => {
            let big = i.to_bigint();
            if let Ok(small) = i64::try_from(&big) {
                Value::int(small)
            } else {
                Value::obj(vm.heap.alloc(Object::LargeInt(big)))
            }
        }
    }
}

/// Exact membership of an interception capability. `Invocation` and
/// `Proceed` are invariant, so an applied target matches only when its origin
/// is the capability class and every index is equivalent.
fn interception_membership(vm: &VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    let Some(Object::Interception(object)) = value.as_obj().and_then(|id| vm.heap.try_get(id)) else {
        return None;
    };
    let origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if origin != object.class {
        return None;
    }
    let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if arguments.is_empty() {
        return None;
    }
    let exact = arguments.len() == object.indices.len()
        && arguments
            .iter()
            .zip(object.indices.iter())
            .all(|(expected, actual)| inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, *expected, *actual));
    Some(ReflectedMembership::from_bool(exact))
}

#[derive(Clone, Copy)]
enum ProductKind {
    Tuple,
    Pack,
}

#[derive(Clone)]
enum ProductRemainder<T> {
    None,
    Unconstrained,
    Typed(T),
}

fn check_structural_product<T: Clone>(
    vm: &mut VM,
    value: Value,
    kind: ProductKind,
    expected_elements: &[(Option<Box<str>>, T)],
    pos_remainder: ProductRemainder<T>,
    lab_remainder: ProductRemainder<T>,
    mut check_elem: impl FnMut(&mut VM, Value, &T) -> ReflectedMembership,
) -> ReflectedMembership {
    let ordered = matches!(kind, ProductKind::Tuple);
    if ordered && !crate::typing::overlay::ordered_tuple_labels_valid(expected_elements.iter().map(|(label, _)| label.as_deref())) {
        return ReflectedMembership::Unavailable;
    }
    let (actual_pos, actual_lab_raw) = match kind {
        ProductKind::Tuple => {
            if let Some(meta) = value.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id).cloned()) {
                let has_labeled_expected = expected_elements.iter().any(|(lbl, _)| lbl.is_some());
                if has_labeled_expected || !matches!(lab_remainder, ProductRemainder::None | ProductRemainder::Unconstrained) {
                    return ReflectedMembership::NotMember;
                }
                let expected_pos_len = expected_elements.len();
                let actual_len = meta.len as usize;
                let len_ok = match pos_remainder {
                    ProductRemainder::None => actual_len == expected_pos_len,
                    ProductRemainder::Unconstrained | ProductRemainder::Typed(_) => actual_len >= expected_pos_len,
                };
                if !len_ok {
                    return ReflectedMembership::NotMember;
                }
                let Ok(vals) = crate::typing::descriptor_materialize::materialize_metadata_tuple_all(vm, value.as_obj().unwrap()) else {
                    return ReflectedMembership::Unavailable;
                };
                (vals, Vec::new())
            } else {
                let Some(view) = vm.tuple_view_value(value) else {
                    return ReflectedMembership::NotMember;
                };
                // A failed physical read must not remove or shift a visible slot.
                let Some(positionals) = (0..view.positional_len()).map(|index| view.get(index)).collect::<Option<Vec<_>>>() else {
                    return ReflectedMembership::Unavailable;
                };
                let Some(labeled) = (view.positional_len()..view.len()).map(|index| view.get(index)).collect::<Option<Vec<_>>>() else {
                    return ReflectedMembership::Unavailable;
                };
                if labeled.len() != view.labels().len() {
                    return ReflectedMembership::Unavailable;
                }
                (positionals, view.labels().iter().copied().zip(labeled).collect())
            }
        }
        ProductKind::Pack => {
            let Some(view) = vm.tuple_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            (view.positionals(), view.labeled_entries())
        }
    };
    let actual_lab: Vec<(Box<str>, Value)> = actual_lab_raw
        .into_iter()
        .map(|(sym, val)| (Box::<str>::from(vm.interner.lookup(sym)), val))
        .collect();

    let expected_pos: Vec<&T> = expected_elements.iter().filter_map(|(lbl, t)| lbl.is_none().then_some(t)).collect();
    let expected_lab: Vec<(&str, &T)> = expected_elements.iter().filter_map(|(lbl, t)| lbl.as_deref().map(|name| (name, t))).collect();

    if actual_pos.len() < expected_pos.len() {
        return ReflectedMembership::NotMember;
    }
    match pos_remainder {
        ProductRemainder::None if actual_pos.len() != expected_pos.len() => {
            return ReflectedMembership::NotMember;
        }
        _ => {}
    }
    if ordered {
        if actual_lab.len() < expected_lab.len()
            || (matches!(lab_remainder, ProductRemainder::None) && actual_lab.len() != expected_lab.len())
            || actual_lab
                .iter()
                .zip(&expected_lab)
                .any(|((actual_name, _), (required_name, _))| actual_name.as_ref() != *required_name)
        {
            return ReflectedMembership::NotMember;
        }
    } else {
        // Retain the legacy Pack policy until its separate migration gate.
        for (name, _) in &expected_lab {
            if !actual_lab.iter().any(|(actual_name, _)| &**actual_name == *name) {
                return ReflectedMembership::NotMember;
            }
        }
        if matches!(lab_remainder, ProductRemainder::None)
            && actual_lab
                .iter()
                .any(|(actual_name, _)| !expected_lab.iter().any(|(name, _)| *name == &**actual_name))
        {
            return ReflectedMembership::NotMember;
        }
    }

    // The source retains all snapshotted components across reentrant checks.
    let root_depth = vm.temp_root_depth();
    vm.push_temp_root(value);
    let result = (|| {
        let fixed_pos_check = all_membership(expected_pos.iter().enumerate(), |(idx, expected_ty)| {
            check_elem(vm, actual_pos[idx], expected_ty)
        });
        if fixed_pos_check == ReflectedMembership::NotMember {
            return ReflectedMembership::NotMember;
        }

        let tail_pos_check = match &pos_remainder {
            ProductRemainder::None | ProductRemainder::Unconstrained => ReflectedMembership::Member,
            ProductRemainder::Typed(rem_ty) => all_membership(actual_pos.iter().skip(expected_pos.len()), |val| check_elem(vm, *val, rem_ty)),
        };
        if tail_pos_check == ReflectedMembership::NotMember {
            return ReflectedMembership::NotMember;
        }

        let fixed_lab_check = all_membership(expected_lab.iter().enumerate(), |(index, (name, expected_ty))| {
            let val = if ordered {
                actual_lab[index].1
            } else {
                actual_lab
                    .iter()
                    .find(|(actual_name, _)| &**actual_name == *name)
                    .map(|(_, val)| *val)
                    .expect("presence verified above")
            };
            check_elem(vm, val, expected_ty)
        });
        if fixed_lab_check == ReflectedMembership::NotMember {
            return ReflectedMembership::NotMember;
        }

        let tail_lab_check = match &lab_remainder {
            ProductRemainder::None | ProductRemainder::Unconstrained => ReflectedMembership::Member,
            ProductRemainder::Typed(rem_ty) if ordered => all_membership(actual_lab.iter().skip(expected_lab.len()), |(_, val)| check_elem(vm, *val, rem_ty)),
            ProductRemainder::Typed(rem_ty) => all_membership(
                actual_lab
                    .iter()
                    .filter(|(actual_name, _)| !expected_lab.iter().any(|(name, _)| *name == &**actual_name)),
                |(_, val)| check_elem(vm, *val, rem_ty),
            ),
        };

        all_membership([fixed_pos_check, tail_pos_check, fixed_lab_check, tail_lab_check], |m| m)
    })();
    vm.truncate_temp_roots(root_depth);
    result
}

#[derive(Clone)]
enum RecordTailCheck<T> {
    Closed,
    OpenParameter,
    Unconstrained { key_type: Option<T> },
    Typed { key_type: Option<T>, value_type: T },
}

fn check_structural_record<T>(
    vm: &mut VM,
    value: Value,
    fields: &[(FieldKey, T, bool)],
    tail: RecordTailCheck<T>,
    mut check_member: impl FnMut(&mut VM, Value, &T) -> ReflectedMembership,
) -> ReflectedMembership {
    let Some(view) = vm.record_view_value(value) else {
        return ReflectedMembership::NotMember;
    };
    let actual_entries = view.entries();

    for (key, _, optional) in fields {
        if !optional && !actual_entries.iter().any(|(k, _)| k == key) {
            return ReflectedMembership::NotMember;
        }
    }

    if matches!(tail, RecordTailCheck::Closed)
        && actual_entries
            .iter()
            .any(|(actual_key, _)| !fields.iter().any(|(expected_key, _, _)| expected_key == actual_key))
    {
        return ReflectedMembership::NotMember;
    }

    let mut saw_unavailable = false;
    for (expected_key, expected_ty, _) in fields {
        if let Some((_, actual_val)) = actual_entries.iter().find(|(k, _)| k == expected_key) {
            match check_member(vm, *actual_val, expected_ty) {
                ReflectedMembership::Member => {}
                ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                ReflectedMembership::Unavailable => saw_unavailable = true,
            }
        }
    }

    let extra_entries = actual_entries
        .iter()
        .filter(|(actual_key, _)| !fields.iter().any(|(expected_key, _, _)| expected_key == actual_key));

    match &tail {
        RecordTailCheck::Closed => {}
        RecordTailCheck::OpenParameter => saw_unavailable = true,
        RecordTailCheck::Unconstrained { key_type } => {
            if let Some(kt) = key_type {
                for (actual_key, _) in extra_entries {
                    let key_val = field_key_to_value(vm, actual_key);
                    match check_member(vm, key_val, kt) {
                        ReflectedMembership::Member => {}
                        ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                        ReflectedMembership::Unavailable => saw_unavailable = true,
                    }
                }
            }
        }
        RecordTailCheck::Typed { key_type, value_type } => {
            for (actual_key, actual_val) in extra_entries {
                if let Some(kt) = key_type {
                    let key_val = field_key_to_value(vm, actual_key);
                    match check_member(vm, key_val, kt) {
                        ReflectedMembership::Member => {}
                        ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                        ReflectedMembership::Unavailable => saw_unavailable = true,
                    }
                }
                match check_member(vm, *actual_val, value_type) {
                    ReflectedMembership::Member => {}
                    ReflectedMembership::NotMember => return ReflectedMembership::NotMember,
                    ReflectedMembership::Unavailable => saw_unavailable = true,
                }
            }
        }
    }

    if saw_unavailable {
        ReflectedMembership::Unavailable
    } else {
        ReflectedMembership::Member
    }
}

fn value_matches_static_value_node(vm: &mut VM, value: Value, pool: MetadataPoolId, node_id: StaticValueNodeId) -> ReflectedMembership {
    let Some(node) = vm
        .typing_registry
        .get_pool(pool)
        .and_then(|loaded| loaded.bundle.static_values.get(node_id.0 as usize))
        .map(|entry| entry.node.clone())
    else {
        return ReflectedMembership::Unavailable;
    };

    match node {
        StaticValueNode::Unit => ReflectedMembership::from_bool(value.is_unit()),
        StaticValueNode::Bool(b) => ReflectedMembership::from_bool(value.as_bool() == Some(b)),
        StaticValueNode::Char(c) => ReflectedMembership::from_bool(value.as_char() == Some(c)),
        StaticValueNode::Int(i) => ReflectedMembership::from_bool(value_matches_bigint(vm, value, &i.to_bigint())),
        StaticValueNode::FloatBits(bits) => {
            let expected = f64::from_bits(bits);
            ReflectedMembership::from_bool(value.as_float().is_some_and(|actual| actual == expected))
        }
        StaticValueNode::String(s) => {
            ReflectedMembership::from_bool(value.as_obj().and_then(|id| vm.heap.as_string(id)).is_some_and(|actual| actual.as_str() == &*s))
        }
        StaticValueNode::Symbol(s) => ReflectedMembership::from_bool(value.as_symbol().ok().is_some_and(|sym| vm.interner.lookup(sym) == &*s)),
        StaticValueNode::SelectorPattern(encoded) => {
            let expected = telos_common::selector::SelectorPattern::try_decode_pattern(&encoded).ok();
            ReflectedMembership::from_bool(
                expected.is_some()
                    && value
                        .as_obj()
                        .and_then(|id| vm.heap.as_selector_pattern(id))
                        .is_some_and(|actual| Some(&actual.pattern) == expected.as_ref()),
            )
        }
        StaticValueNode::Type(ty_node) | StaticValueNode::StaticTerm(ty_node) => {
            let Some(actual) = reified_value_denotation(vm, value) else {
                return ReflectedMembership::NotMember;
            };
            let Some(owner) = actual.owner(vm) else {
                return ReflectedMembership::Unavailable;
            };
            let expected_ty = RuntimeTypeRef::Base { pool, node: ty_node };
            match relation::canonical_type_eq(owner, &vm.typing_registry, actual.ty, expected_ty) {
                Some(eq) => ReflectedMembership::from_bool(eq),
                None => ReflectedMembership::Unavailable,
            }
        }
        StaticValueNode::Range(_) => ReflectedMembership::Unavailable,
        StaticValueNode::Tuple(expected_elems) => {
            let actual_pos = if let Some(id) = value.as_obj().filter(|id| vm.heap.as_metadata_tuple(*id).is_some()) {
                let meta_len = vm.heap.as_metadata_tuple(id).unwrap().len as usize;
                if meta_len != expected_elems.len() {
                    return ReflectedMembership::NotMember;
                }
                let Ok(vals) = crate::typing::descriptor_materialize::materialize_metadata_tuple_all(vm, id) else {
                    return ReflectedMembership::Unavailable;
                };
                vals
            } else {
                let Some(view) = vm.tuple_view_value(value) else {
                    return ReflectedMembership::NotMember;
                };
                if view.labeled_len() != 0 || view.positional_len() != expected_elems.len() {
                    return ReflectedMembership::NotMember;
                }
                view.positionals()
            };
            all_membership(actual_pos.into_iter().zip(expected_elems.iter()), |(val, expected_id)| {
                value_matches_static_value_node(vm, val, pool, *expected_id)
            })
        }
        StaticValueNode::LabeledTuple { positionals, labeled } => {
            let (actual_positionals, actual_labeled) = if let Some(id) = value.as_obj().filter(|id| vm.heap.as_metadata_tuple(*id).is_some()) {
                let meta_len = vm.heap.as_metadata_tuple(id).unwrap().len as usize;
                if !labeled.is_empty() || meta_len != positionals.len() {
                    return ReflectedMembership::NotMember;
                }
                let Ok(vals) = crate::typing::descriptor_materialize::materialize_metadata_tuple_all(vm, id) else {
                    return ReflectedMembership::Unavailable;
                };
                (vals, Vec::new())
            } else {
                let Some(view) = vm.tuple_view_value(value) else {
                    return ReflectedMembership::NotMember;
                };
                if view.positional_len() != positionals.len() || view.labeled_len() != labeled.len() {
                    return ReflectedMembership::NotMember;
                }
                (view.positionals(), view.labeled_entries())
            };
            let positional_membership = all_membership(actual_positionals.into_iter().zip(positionals.iter()), |(actual, expected)| {
                value_matches_static_value_node(vm, actual, pool, *expected)
            });
            if positional_membership == ReflectedMembership::NotMember {
                return ReflectedMembership::NotMember;
            }
            let labeled_membership = all_membership(
                actual_labeled.into_iter().zip(labeled.iter()),
                |((actual_label, actual), (expected_label, expected))| {
                    if vm.interner.lookup(actual_label) != expected_label.as_ref() {
                        return ReflectedMembership::NotMember;
                    }
                    value_matches_static_value_node(vm, actual, pool, *expected)
                },
            );
            all_membership([positional_membership, labeled_membership], |membership| membership)
        }
        StaticValueNode::Sequence {
            family,
            result_type: _,
            elements,
        } => {
            let Some(obj_id) = value.as_obj() else {
                return ReflectedMembership::NotMember;
            };
            let actual_elems: Vec<Value> = match family {
                StaticSequenceFamilyRef::Array => {
                    let Some(arr) = vm.heap.as_array(obj_id) else {
                        return ReflectedMembership::NotMember;
                    };
                    arr.elements().to_vec()
                }
                StaticSequenceFamilyRef::Vector => {
                    let Some(vec) = vm.heap.as_vector(obj_id) else {
                        return ReflectedMembership::NotMember;
                    };
                    vec.elements().to_vec()
                }
            };
            if actual_elems.len() != elements.len() {
                return ReflectedMembership::NotMember;
            }
            all_membership(actual_elems.into_iter().zip(elements.iter()), |(val, expected_id)| {
                value_matches_static_value_node(vm, val, pool, *expected_id)
            })
        }
        StaticValueNode::Record(fields) => {
            let Some(view) = vm.record_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            if view.len() != fields.len() {
                return ReflectedMembership::NotMember;
            }
            let pairs: Vec<(Option<Value>, StaticValueNodeId)> = fields
                .iter()
                .map(|(k_ref, v_id)| {
                    let key = from_field_key_ref(k_ref);
                    (view.get(&key), *v_id)
                })
                .collect();
            all_membership(pairs, |(actual_opt, expected_id)| match actual_opt {
                Some(actual_val) => value_matches_static_value_node(vm, actual_val, pool, expected_id),
                None => ReflectedMembership::NotMember,
            })
        }
        StaticValueNode::Pack { positionals, labeled } => {
            let Some(view) = vm.tuple_view_value(value) else {
                return ReflectedMembership::NotMember;
            };
            if view.positional_len() != positionals.len() || view.labeled_len() != labeled.len() {
                return ReflectedMembership::NotMember;
            }
            let actual_pos = view.positionals();
            let actual_lab: Vec<(Box<str>, Value)> = view
                .labeled_entries()
                .into_iter()
                .map(|(sym, val)| (Box::<str>::from(vm.interner.lookup(sym)), val))
                .collect();
            let pos_res = all_membership(actual_pos.into_iter().zip(positionals.iter()), |(val, id)| {
                value_matches_static_value_node(vm, val, pool, *id)
            });
            if pos_res == ReflectedMembership::NotMember {
                return ReflectedMembership::NotMember;
            }
            let lab_res = all_membership(labeled.iter(), |(expected_name, id)| {
                let Some((_, val)) = actual_lab.iter().find(|(actual_name, _)| **actual_name == **expected_name) else {
                    return ReflectedMembership::NotMember;
                };
                value_matches_static_value_node(vm, *val, pool, *id)
            });
            all_membership([pos_res, lab_res], |m| m)
        }
        StaticValueNode::Data {
            owner,
            result_type: _,
            components,
        } => {
            let Some(expected_class) = vm.typing_registry.resolve_nominal(&owner) else {
                return ReflectedMembership::Unavailable;
            };
            if value.class(vm) != expected_class {
                return ReflectedMembership::NotMember;
            }
            let mut pairs = Vec::with_capacity(components.len());
            for (comp_ref, val_id) in components.iter() {
                let Ok(actual_comp) = vm.get_data_component(value, comp_ref.index) else {
                    return ReflectedMembership::NotMember;
                };
                pairs.push((actual_comp, *val_id));
            }
            all_membership(pairs, |(actual_comp, val_id)| value_matches_static_value_node(vm, actual_comp, pool, val_id))
        }
        StaticValueNode::Variant {
            variant,
            result_type: _,
            fields,
        } => {
            let Some(rid) = vm.runtime_variant_of(value) else {
                return ReflectedMembership::NotMember;
            };
            let Some(descriptor) = vm.adt_registry.variant_descriptor(rid) else {
                return ReflectedMembership::Unavailable;
            };
            let Ok(owner_module) = from_stable_module(&variant.owner.module) else {
                return ReflectedMembership::Unavailable;
            };
            let [owner_name] = variant.owner.path.as_ref() else {
                return ReflectedMembership::Unavailable;
            };
            let Ok(expected_selector) = Selector::try_decode_exact(&variant.selector) else {
                return ReflectedMembership::Unavailable;
            };
            let expected_variant = VariantId::new(
                telos_semantic::identity::DeclarationId::new(owner_module, owner_name.clone()),
                expected_selector,
            );
            if descriptor.semantic_id != expected_variant {
                return ReflectedMembership::NotMember;
            }
            let mut pairs = Vec::with_capacity(fields.len());
            for (field_ref, val_id) in fields.iter() {
                let Ok(actual_field) = vm.case_payload_at(value, field_ref.index as usize) else {
                    return ReflectedMembership::NotMember;
                };
                pairs.push((actual_field, *val_id));
            }
            all_membership(pairs, |(actual_field, val_id)| value_matches_static_value_node(vm, actual_field, pool, val_id))
        }
    }
}

enum CallableCheckTarget<'a> {
    Reified(RuntimeTypeRef),
    Surface {
        term: &'a SurfaceTypeTerm,
        resolved_recipes: &'a HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    },
}

fn single_arm_method_id(vm: &VM, head_id: ObjRef, route_arms: Option<&[Option<ObjRef>]>) -> Option<ObjRef> {
    if let Some(arms) = route_arms {
        let mut active = arms.iter().flatten().copied();
        let first = active.next()?;
        if active.next().is_some() {
            return None;
        }
        return Some(first);
    }
    let head = vm.heap.method(head_id);
    match head.route.as_deref() {
        Some(MethodRoute::Head { arms }) => {
            let mut active = arms.iter().flatten().copied();
            let first = active.next()?;
            if active.next().is_some() {
                return None;
            }
            Some(first)
        }
        _ => Some(head_id),
    }
}

fn check_method_arm_callable(
    vm: &mut VM,
    arm_id: ObjRef,
    receiver: Value,
    right_target: CallableCheckTarget<'_>,
    viewer: Option<&ModuleId>,
) -> ReflectedMembership {
    let Some(call_ref) = vm.typing_registry.method_semantics.get(arm_id) else {
        return ReflectedMembership::Unavailable;
    };
    let declaring_class = vm.heap.method(arm_id).holder;
    let (receiver_class, is_class_side, receiver_type) = match receiver.as_obj() {
        Some(id) if matches!(vm.heap.get(id), Object::Class(_)) => (id, true, None),
        _ => (receiver.class(vm), false, Some(reify::runtime_type_of_value(vm, receiver))),
    };
    let rel_target = match right_target {
        CallableCheckTarget::Reified(ty) => relation::CallableTarget::Reified(ty),
        CallableCheckTarget::Surface { term, resolved_recipes } => relation::CallableTarget::Surface { term, resolved_recipes },
    };
    let result_override = vm.typing_registry.method_semantics.result_override(arm_id);
    match relation::method_callable_satisfies_target(
        &vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.dispatch_world,
        &vm.module_registry,
        &vm.universe.classes,
        &vm.interner,
        call_ref.pool,
        call_ref.record.0 as usize,
        receiver_type,
        receiver_class,
        is_class_side,
        declaring_class,
        result_override,
        rel_target,
        viewer,
    ) {
        Some(matched) => ReflectedMembership::from_bool(matched),
        None => ReflectedMembership::Unavailable,
    }
}

fn check_callable_membership(vm: &mut VM, value: Value, target: CallableCheckTarget<'_>, viewer: Option<&ModuleId>) -> ReflectedMembership {
    let Some(obj_id) = value.as_obj() else {
        return ReflectedMembership::NotMember;
    };

    let retained = vm.heap.retained_runtime_type(obj_id).or_else(|| match vm.heap.get(obj_id) {
        Object::Block(block) => vm.heap.retained_runtime_type(block.closure),
        _ => None,
    });
    if let Some(actual_ty) = retained {
        let matched = match target {
            CallableCheckTarget::Reified(right_ty) => relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual_ty, right_ty),
            CallableCheckTarget::Surface { term, resolved_recipes } => relation::runtime_type_satisfies_surface_term(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual_ty,
                term,
                resolved_recipes,
                viewer,
            ),
        };
        return match matched {
            Some(b) => ReflectedMembership::from_bool(b),
            None => ReflectedMembership::Unavailable,
        };
    }

    match vm.heap.get(obj_id) {
        Object::Block(_) | Object::Closure(_) | Object::AssociatedFamily(_) => ReflectedMembership::Unavailable,
        Object::BoundMethod(bound) => {
            let bound_method = bound.method;
            let bound_arms = bound.route_arms.clone();
            let bound_receiver = bound.receiver;
            let Some(arm_id) = single_arm_method_id(vm, bound_method, bound_arms.as_deref()) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, bound_receiver, target, viewer)
        }
        Object::Family(family) => {
            // The legacy callable membership path uses the original exact
            // acquisition. It cannot establish a restricted union's type.
            if family.restricted_scope.is_some()
                || !family.conditional.is_empty()
                || family.trait_dispatch.is_some()
                || family
                    .pattern_authority
                    .as_ref()
                    .is_some_and(|authority| !authority.lease.trait_dispatch.is_empty())
            {
                return ReflectedMembership::Unavailable;
            }
            let receiver = family.receiver;
            let crate::heap::FamilySpec::Exact(sym) = family.spec else {
                return ReflectedMembership::Unavailable;
            };
            let lookup_class = match receiver.as_obj() {
                Some(cls_id) if matches!(vm.heap.get(cls_id), Object::Class(_)) => vm.heap.class(cls_id).class,
                _ => receiver.class(vm),
            };
            let Some((binding, _)) = vm.dispatch_world.lookup_method_with_definer(&vm.heap, lookup_class, sym) else {
                return ReflectedMembership::Unavailable;
            };
            let Some(arm_id) = single_arm_method_id(vm, binding.head(), None) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, receiver, target, viewer)
        }
        Object::BoundMethodFamily(bound_family) => {
            let family_id = bound_family.family;
            let receiver = bound_family.receiver;
            let fam = vm.heap.method_family(family_id);
            if !fam.rest_candidates.is_empty() || fam.exact_methods.len() != 1 {
                return ReflectedMembership::Unavailable;
            }
            let binding = fam.exact_methods.values().next().expect("length 1").clone();
            let Some(arm_id) = single_arm_method_id(vm, binding.head(), binding.route_arms()) else {
                return ReflectedMembership::Unavailable;
            };
            check_method_arm_callable(vm, arm_id, receiver, target, viewer)
        }
        Object::Interception(obj) => match &obj.payload {
            crate::heap::interception::InterceptionPayload::Proceed { .. } => ReflectedMembership::Unavailable,
            crate::heap::interception::InterceptionPayload::Invocation { .. } => ReflectedMembership::NotMember,
        },
        _ => ReflectedMembership::NotMember,
    }
}

fn base_tuple_elements(pool: MetadataPoolId, elements: &[TupleElementRef]) -> Vec<(Option<Box<str>>, RuntimeTypeRef)> {
    elements.iter().map(|e| (e.label.clone(), RuntimeTypeRef::Base { pool, node: e.ty })).collect()
}

fn base_tuple_remainder(pool: MetadataPoolId, rem: AnonymousTupleRemainderRef) -> ProductRemainder<RuntimeTypeRef> {
    match rem {
        AnonymousTupleRemainderRef::None => ProductRemainder::None,
        AnonymousTupleRemainderRef::Unconstrained => ProductRemainder::Unconstrained,
        AnonymousTupleRemainderRef::Typed(node) => ProductRemainder::Typed(RuntimeTypeRef::Base { pool, node }),
    }
}

/// Checks one retained value against a reified target type with an optional lexical viewer.
pub(crate) fn reflected_value_membership_with_viewer(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> ReflectedMembership {
    match target {
        RuntimeTypeRef::Overlay(id) => {
            let Some(node) = vm.runtime_typing_context.overlay.type_node(id).cloned() else {
                return ReflectedMembership::Unavailable;
            };
            if let Some(atom) = MembershipAtom::from_overlay(&node) {
                return atom.check(vm, value);
            }
            match node {
                RuntimeOverlayTypeNode::Nominal { .. } => unreachable!("nominal membership atom"),
                RuntimeOverlayTypeNode::ExactCase { variant, enum_type } => {
                    let unwrapped = vm.unwrap_existential(value);
                    let Some(case) = vm.runtime_variant_of(unwrapped).and_then(|id| vm.adt_registry.variant_descriptor(id)) else {
                        return ReflectedMembership::NotMember;
                    };
                    let Some(owner) = vm
                        .typing_registry
                        .declaration_identity(&case.semantic_id.owner.module, &case.semantic_id.owner.name)
                        .or_else(|| {
                            vm.adt_registry
                                .enum_descriptor(case.enum_id)
                                .and_then(|desc| vm.typing_registry.declaration_for_nominal(desc.root_class))
                        })
                    else {
                        return ReflectedMembership::Unavailable;
                    };
                    if owner != &variant.owner || case.semantic_id.selector.encode() != variant.selector.as_ref() {
                        return ReflectedMembership::NotMember;
                    }
                    reflected_value_membership_with_viewer(vm, unwrapped, enum_type, viewer)
                }
                RuntimeOverlayTypeNode::Union(members) => {
                    any_membership(members.iter(), |member| reflected_value_membership_with_viewer(vm, value, *member, viewer))
                }
                RuntimeOverlayTypeNode::Intersection(members) => {
                    all_membership(members.iter(), |member| reflected_value_membership_with_viewer(vm, value, *member, viewer))
                }
                RuntimeOverlayTypeNode::Tuple(elements) => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::OpenTuple {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    let remainder = |remainder| match remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => ProductRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => ProductRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => ProductRemainder::Typed(ty),
                    };
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        remainder(positional_remainder),
                        remainder(labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::Pack(elements) => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::OpenPack {
                    elements,
                    positional_remainder,
                    labeled_remainder,
                } => {
                    let expected: Vec<(Option<Box<str>>, RuntimeTypeRef)> = elements.iter().map(|e| (e.label.clone(), e.ty)).collect();
                    let remainder = |remainder| match remainder {
                        crate::typing::overlay::RuntimePackRemainder::None => ProductRemainder::None,
                        crate::typing::overlay::RuntimePackRemainder::Unconstrained => ProductRemainder::Unconstrained,
                        crate::typing::overlay::RuntimePackRemainder::Typed(ty) => ProductRemainder::Typed(ty),
                    };
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        remainder(positional_remainder),
                        remainder(labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                RuntimeOverlayTypeNode::Record(fields) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = fields.iter().map(|f| (f.key.clone(), f.ty, false)).collect();
                    check_structural_record(vm, value, &expected, RecordTailCheck::Closed, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = fields.iter().map(|f| (f.key.clone(), f.ty, false)).collect();
                    let tail = match remainder {
                        crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type } => RecordTailCheck::Unconstrained { key_type },
                        crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type, value_type } => RecordTailCheck::Typed { key_type, value_type },
                    };
                    check_structural_record(vm, value, &expected, tail, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                RuntimeOverlayTypeNode::Callable { .. } => check_callable_membership(vm, value, CallableCheckTarget::Reified(target), viewer),
                RuntimeOverlayTypeNode::Applied { .. } => check_applied_membership(vm, value, target, viewer),
                RuntimeOverlayTypeNode::SurfaceOf(inner) => {
                    // A proxy's source type describes what it wraps, not what
                    // its generated class exposes. Always inspect the actual
                    // public stub routes (and local root methods) for SurfaceOf.
                    if vm.generated_proxy_source_surface(value).is_some() {
                        return check_reified_surface_membership(vm, value, target, viewer);
                    }
                    match reflected_value_membership_with_viewer(vm, value, inner, viewer) {
                        ReflectedMembership::Member => ReflectedMembership::Member,
                        _ => check_reified_surface_membership(vm, value, target, viewer),
                    }
                }
                RuntimeOverlayTypeNode::Surface(_) => check_reified_surface_membership(vm, value, target, viewer),
                RuntimeOverlayTypeNode::Special(_)
                | RuntimeOverlayTypeNode::TypePack(_)
                | RuntimeOverlayTypeNode::LabeledTypePack(_)
                | RuntimeOverlayTypeNode::CompleteTypePack { .. }
                | RuntimeOverlayTypeNode::TypeLambda { .. }
                | RuntimeOverlayTypeNode::SelfType(_)
                | RuntimeOverlayTypeNode::CallKey(_)
                | RuntimeOverlayTypeNode::SurfaceSelf(_) => ReflectedMembership::Unavailable,
            }
        }
        RuntimeTypeRef::Base { pool, node } => {
            let Some(form) = vm
                .typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                .map(|entry| entry.form.clone())
            else {
                return ReflectedMembership::Unavailable;
            };
            if let Some(atom) = MembershipAtom::from_base(vm, &form) {
                return atom.check(vm, value);
            }
            match form {
                TypeNode::Any | TypeNode::Never | TypeNode::Unit | TypeNode::ConstInt(_) | TypeNode::Nominal { .. } => unreachable!("base membership atom"),
                TypeNode::Exact(val_node) => value_matches_static_value_node(vm, value, pool, val_node),
                TypeNode::TypeForm(kind_node) => {
                    let value = vm.unwrap_existential(value);
                    // A class object denotes its proper instance family, not
                    // the potentially arrow-kinded constructor declaration.
                    if value.as_obj().is_some_and(|object| vm.heap.as_class(object).is_some()) {
                        return match vm
                            .typing_registry
                            .get_pool(pool)
                            .and_then(|loaded| loaded.bundle.kinds.get(kind_node.0 as usize))
                        {
                            Some(kind) => ReflectedMembership::from_bool(matches!(kind.node, telos_type_meta::kind::KindNode::Type)),
                            None => ReflectedMembership::Unavailable,
                        };
                    }
                    let Some(actual) = reified_value_denotation(vm, value) else {
                        return ReflectedMembership::NotMember;
                    };
                    let Some(owner) = actual.owner(vm) else {
                        return ReflectedMembership::Unavailable;
                    };
                    match relation::runtime_type_kind_matches_base_kind(owner, &vm.typing_registry, actual.ty, pool, kind_node) {
                        Some(matched) => ReflectedMembership::from_bool(matched),
                        None => ReflectedMembership::Unavailable,
                    }
                }
                TypeNode::Union(members) => any_membership(members.iter(), |member| {
                    reflected_value_membership_with_viewer(vm, value, RuntimeTypeRef::Base { pool, node: *member }, viewer)
                }),
                TypeNode::Intersection(members) => all_membership(members.iter(), |member| {
                    reflected_value_membership_with_viewer(vm, value, RuntimeTypeRef::Base { pool, node: *member }, viewer)
                }),
                TypeNode::Tuple(elements) => {
                    if elements.iter().any(|e| e.presence != StructuralMemberPresenceRef::Required) {
                        return ReflectedMembership::Unavailable;
                    }
                    let expected = base_tuple_elements(pool, &elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        ProductRemainder::None,
                        ProductRemainder::None,
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::OpenTuple(open) => {
                    if open.elements.iter().any(|e| e.presence != StructuralMemberPresenceRef::Required) {
                        return ReflectedMembership::Unavailable;
                    }
                    let expected = base_tuple_elements(pool, &open.elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Tuple,
                        &expected,
                        base_tuple_remainder(pool, open.positional_remainder),
                        base_tuple_remainder(pool, open.labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::Pack(pack) => {
                    let expected = base_tuple_elements(pool, &pack.elements);
                    check_structural_product(
                        vm,
                        value,
                        ProductKind::Pack,
                        &expected,
                        base_tuple_remainder(pool, pack.positional_remainder),
                        base_tuple_remainder(pool, pack.labeled_remainder),
                        |vm, v, ty| reflected_value_membership_with_viewer(vm, v, *ty, viewer),
                    )
                }
                TypeNode::Record(fields) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    check_structural_record(vm, value, &expected, RecordTailCheck::Closed, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::AnonymousRecord(anon) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = anon
                        .fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    let tail = match anon.remainder {
                        AnonymousRecordRemainderRef::Unconstrained => RecordTailCheck::Unconstrained { key_type: None },
                        AnonymousRecordRemainderRef::Typed(val_node) => RecordTailCheck::Typed {
                            key_type: None,
                            value_type: RuntimeTypeRef::Base { pool, node: val_node },
                        },
                        AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                        },
                        AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => RecordTailCheck::Typed {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                            value_type: RuntimeTypeRef::Base { pool, node: value_type },
                        },
                    };
                    check_structural_record(vm, value, &expected, tail, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::GeneralRecord(gen_rec) => {
                    let expected: Vec<(FieldKey, RuntimeTypeRef, bool)> = gen_rec
                        .fields
                        .iter()
                        .map(|f| {
                            (
                                from_field_key_ref(&f.key),
                                RuntimeTypeRef::Base { pool, node: f.ty },
                                f.presence == StructuralMemberPresenceRef::Optional,
                            )
                        })
                        .collect();
                    let tail = match gen_rec.tail {
                        GeneralRecordTailRef::Closed => RecordTailCheck::Closed,
                        GeneralRecordTailRef::Parameter(_) => RecordTailCheck::OpenParameter,
                        GeneralRecordTailRef::AnonymousUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                        },
                        GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => RecordTailCheck::Typed {
                            key_type: Some(RuntimeTypeRef::Base { pool, node: key_type }),
                            value_type: RuntimeTypeRef::Base { pool, node: value_type },
                        },
                    };
                    check_structural_record(vm, value, &expected, tail, |vm, v, ty| {
                        reflected_value_membership_with_viewer(vm, v, *ty, viewer)
                    })
                }
                TypeNode::OpenRecord(_) => {
                    if vm.record_view_value(value).is_none() {
                        ReflectedMembership::NotMember
                    } else {
                        ReflectedMembership::Unavailable
                    }
                }
                TypeNode::Callable(_) | TypeNode::CallableFromPacks { .. } => {
                    check_callable_membership(vm, value, CallableCheckTarget::Reified(target), viewer)
                }
                TypeNode::TupleFromPacks { .. } | TypeNode::PackFromPacks { .. } => {
                    let empty_env = RuntimeTypeEnvironment::new(Vec::new());
                    if let Some(normalized) = instantiate_ground_type_recipe(
                        RuntimeTypeRecipe::Template(target),
                        &empty_env,
                        &mut vm.runtime_typing_context,
                        &vm.typing_registry,
                    ) && normalized != target
                    {
                        return reflected_value_membership_with_viewer(vm, value, normalized, viewer);
                    }
                    ReflectedMembership::Unavailable
                }
                TypeNode::Applied { .. } => check_applied_membership(vm, value, target, viewer),
                TypeNode::Existential { trait_application, associated } => {
                    use super::runtime_conformance::{
                        check_runtime_conformance_constraint, lacks_nominal_conformance, reduce_associated_projection_runtime, value_receiver_runtime_type,
                    };

                    let value = vm.unwrap_existential(value);
                    if lacks_nominal_conformance(vm, value) {
                        return ReflectedMembership::NotMember;
                    }
                    let subject = value_receiver_runtime_type(vm, value);
                    let declaration = &trait_application.declaration;
                    let arguments = trait_application
                        .arguments
                        .iter()
                        .map(|&node| RuntimeTypeRef::Base { pool, node })
                        .collect::<Vec<_>>();
                    match check_runtime_conformance_constraint(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, subject, declaration, &arguments) {
                        None => return ReflectedMembership::Unavailable,
                        Some(false) => return ReflectedMembership::NotMember,
                        Some(true) => {}
                    }
                    for binding in associated {
                        let Some(actual) = reduce_associated_projection_runtime(
                            subject,
                            declaration,
                            &arguments,
                            &binding.requirement,
                            &mut vm.runtime_typing_context,
                            &vm.typing_registry,
                        ) else {
                            return ReflectedMembership::Unavailable;
                        };
                        let expected = RuntimeTypeRef::Base { pool, node: binding.ty };
                        if !super::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, actual, expected) {
                            return ReflectedMembership::NotMember;
                        }
                    }
                    ReflectedMembership::Member
                }
                TypeNode::Surface(_) | TypeNode::RecursiveSurface(_) => check_reified_surface_membership(vm, value, target, viewer),
                // A closed `X::Surface` published in a pool is the same type as
                // the runtime `SurfaceOf(X)` that instantiation builds.
                TypeNode::TypeMemberProjection(projection)
                    if projection.arguments.is_empty()
                        && matches!(&projection.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if &**name == "Surface") =>
                {
                    let surface = vm
                        .runtime_typing_context
                        .overlay
                        .type_ref(RuntimeOverlayTypeNode::SurfaceOf(RuntimeTypeRef::Base {
                            pool,
                            node: projection.subject,
                        }));
                    reflected_value_membership_with_viewer(vm, value, surface, viewer)
                }
                TypeNode::ExactCase { variant, enum_type } => {
                    let unwrapped = vm.unwrap_existential(value);
                    let Some(case) = vm.runtime_variant_of(unwrapped).and_then(|id| vm.adt_registry.variant_descriptor(id)) else {
                        return ReflectedMembership::NotMember;
                    };
                    let Some(owner) = vm
                        .typing_registry
                        .declaration_identity(&case.semantic_id.owner.module, &case.semantic_id.owner.name)
                        .or_else(|| {
                            vm.adt_registry
                                .enum_descriptor(case.enum_id)
                                .and_then(|desc| vm.typing_registry.declaration_for_nominal(desc.root_class))
                        })
                    else {
                        return ReflectedMembership::Unavailable;
                    };
                    if owner != &variant.owner || case.semantic_id.selector.encode() != variant.selector.as_ref() {
                        return ReflectedMembership::NotMember;
                    }
                    reflected_value_membership_with_viewer(vm, unwrapped, RuntimeTypeRef::Base { pool, node: enum_type }, viewer)
                }
                TypeNode::SurfaceSelf(_)
                | TypeNode::StaticData(_)
                | TypeNode::BoundType(_)
                | TypeNode::Parameter(_)
                | TypeNode::SelfType(_)
                | TypeNode::TypeLambda(_)
                | TypeNode::AssociatedProjection { .. }
                | TypeNode::TypePack(_)
                | TypeNode::OpenTypePack { .. }
                | TypeNode::LabeledTypePack(_)
                | TypeNode::OpenLabeledTypePack { .. }
                | TypeNode::CompleteTypePack { .. }
                | TypeNode::TypePackConcat(_)
                | TypeNode::LabeledTypePackConcat(_)
                | TypeNode::TypeMemberProjection(_)
                | TypeNode::StaticApplication(_) => ReflectedMembership::Unavailable,
            }
        }
    }
}

fn check_reified_surface_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> ReflectedMembership {
    let actual = reify::runtime_type_of_value(vm, value);
    let value_class = value.class(vm);
    let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
    match relation::value_satisfies_runtime_surface(
        &vm.runtime_typing_context,
        &vm.typing_registry,
        &vm.heap,
        &vm.dispatch_world,
        &vm.module_registry,
        &vm.universe.classes,
        &vm.interner,
        actual,
        value_class,
        class_side_target,
        target,
        viewer,
    ) {
        Some(true) => ReflectedMembership::Member,
        Some(false) => ReflectedMembership::NotMember,
        None => ReflectedMembership::Unavailable,
    }
}

/// Membership in an application whose every argument is `Dynamic`, such as
/// Universe's `PositionalPackView<Dynamic>`.
///
/// `Dynamic` admits every argument, so the application constrains only the
/// declaration: a value belongs exactly when its class descends from the
/// applied origin. This decides values that retain no type arguments, such as
/// data cases. Returns `None` for any other target.
fn dynamic_application_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    let arguments = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    if arguments.is_empty()
        || !arguments
            .iter()
            .all(|argument| matches!(argument, crate::typing::overlay::RuntimeStaticArgument::DynamicType))
    {
        return None;
    }
    let origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    Some(ReflectedMembership::from_bool(value_in_class_ancestry(vm, value, origin)))
}

/// Membership of a native `Option` value in an applied `Option<X>`.
///
/// Native `Some`/`None` carry no retained type arguments (an unspecialized
/// `Some` reifies as its bare variant class), so the applied relation alone
/// cannot decide them. `Option` is an immutable covariant sum: `None` belongs
/// to every `Option<X>`, and `Some(v)` belongs to `Option<X>` exactly when `v`
/// belongs to `X`. Returns `None` when `value` is not a native Option or
/// `target` is not an application of the native Option declaration.
fn native_option_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> Option<ReflectedMembership> {
    if !vm.is_option_value(value) {
        return None;
    }
    // Specialized Option values carry exact runtime type evidence; let
    // check_applied_membership validate actual <: target rather than inferring
    // membership from the payload or ignoring None's exact specialization.
    if vm.runtime_sum_specialization_of(value).is_some() {
        return None;
    }
    let variants = vm.adt_registry.native_option_variants()?;
    let enum_id = vm.adt_registry.variant_descriptor(variants.some)?.enum_id;
    let root = vm.adt_registry.enum_descriptor(enum_id)?.root_class;
    if inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target)? != root {
        return None;
    }
    let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    let [payload_type] = arguments.as_slice() else {
        return None;
    };
    let payload_type = *payload_type;
    if value.is_none() {
        return Some(ReflectedMembership::Member);
    }
    let payload = vm.unwrap_some_value(value)?;
    Some(reflected_value_membership_with_viewer(vm, payload, payload_type, viewer))
}

/// Recognize refined type-value classifiers without requiring runtime classes
/// for the intrinsic declarations. Name filtering is exclusively negative;
/// positive authority comes from the canonical semantic recognizer.
fn refined_type_value_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> Option<ReflectedMembership> {
    use crate::typing::overlay::RuntimeStaticArgument;
    use telos_semantic::typing_builtins::{TypingBuiltin, TypingBuiltins};

    let origin = match target {
        RuntimeTypeRef::Base { pool, node } => match &vm.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
            TypeNode::Applied { origin, .. } => RuntimeTypeRef::Base { pool, node: *origin },
            _ => return None,
        },
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Applied { origin, .. } => *origin,
            _ => return None,
        },
    };
    let declaration = match origin {
        RuntimeTypeRef::Base { pool, node } => match &vm.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
            TypeNode::Nominal { declaration } => declaration,
            _ => return None,
        },
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Nominal { class } => vm.typing_registry.declaration_for_nominal(*class)?,
            _ => return None,
        },
    };
    if !matches!(declaration.path.as_ref(), [name] if matches!(name.as_ref(), "SubtypeOf" | "TestOf" | "Meta")) {
        return None;
    }
    let builtin = {
        let mut adapter = relation::RuntimeTypes::new(&vm.runtime_typing_context, &vm.typing_registry);
        let builtin = TypingBuiltins::shared()?.classify(&adapter.declaration(declaration)?)?;
        if !matches!(builtin, TypingBuiltin::SubtypeOf | TypingBuiltin::TestOf | TypingBuiltin::Meta) {
            return None;
        }
        let Some(ty) = adapter.ty(target) else {
            return Some(ReflectedMembership::Unavailable);
        };
        let Some((classifier, _)) = telos_semantic::types::classifier::refined_type_value_carrier_bound(&adapter.store, ty) else {
            return Some(ReflectedMembership::Unavailable);
        };
        if classifier != builtin {
            return Some(ReflectedMembership::Unavailable);
        }
        builtin
    };
    let Some(arguments) = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, target) else {
        return Some(ReflectedMembership::Unavailable);
    };
    let [RuntimeStaticArgument::Term(bound)] = arguments.as_slice() else {
        return Some(ReflectedMembership::Unavailable);
    };
    let value = vm.unwrap_existential(value);
    let Some(actual) = reified_value_denotation(vm, value) else {
        return Some(ReflectedMembership::NotMember);
    };
    if actual.owner(vm).is_none() || (actual.context.is_some() && matches!(actual.ty, RuntimeTypeRef::Overlay(_))) {
        // A foreign overlay is not a VM-global denotation. Its relocation
        // must be explicit before it can participate in this judgment.
        return Some(ReflectedMembership::Unavailable);
    }
    let object = value.as_obj().expect("reified value is a heap object");
    let is_class = vm.heap.as_class(object).is_some();
    if builtin == TypingBuiltin::Meta && !is_class {
        return Some(ReflectedMembership::NotMember);
    }
    let complete = if let Some(evidence) = vm.heap.runtime_test_evidence(object) {
        if evidence.target() != actual.ty {
            return Some(ReflectedMembership::Unavailable);
        }
        true
    } else if is_class {
        match certify_total_target(vm, actual.ty, 0, &mut HashSet::new()) {
            Ok(true) => true,
            // Generic class objects denote a proper instance family, not
            // their arrow-kinded origin. Until that denotation is supported,
            // do not use it to refute a classifier membership judgment.
            _ => return Some(ReflectedMembership::Unavailable),
        }
    } else {
        false
    };
    // Kind and closedness establish a proper denotation independently of
    // testability. In particular, SubtypeOf does not require an admission
    // witness, and a non-proper type constructor is not a proper carrier.
    let denotation = if is_class || complete {
        actual.ty
    } else {
        {
            let mut adapter = relation::RuntimeTypes::new(&vm.runtime_typing_context, &vm.typing_registry);
            let Some(ty) = adapter.ty(actual.ty) else {
                return Some(ReflectedMembership::Unavailable);
            };
            if !adapter.store.is_proper_type(ty) {
                return Some(ReflectedMembership::NotMember);
            }
        }
        let Ok(ground) = ground_test_bound(vm, actual.ty) else {
            return Some(ReflectedMembership::Unavailable);
        };
        ground
    };
    let Ok(bound) = ground_test_bound(vm, *bound) else {
        return Some(ReflectedMembership::Unavailable);
    };
    Some(
        match relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, denotation, bound) {
            Some(false) => ReflectedMembership::NotMember,
            Some(true) if builtin == TypingBuiltin::SubtypeOf || complete => ReflectedMembership::Member,
            _ => ReflectedMembership::Unavailable,
        },
    )
}

/// Walks the full transitive superclass chain from `actual` to `target_origin`,
/// projecting generic type arguments step-by-step across intermediate
/// `superclass_template` links (for example `class C : B<Int>` where
/// `class B<T> : A<List<T>>`). Returns `None` if `actual` does not carry
/// authoritative specialization at `target_origin` or if any intermediate
/// generic superclass link lacks an authoritative template.
fn project_applied_subject_to_target(vm: &mut VM, actual: RuntimeTypeRef, target_origin: ClassId) -> Option<RuntimeTypeRef> {
    use crate::typing::overlay::RuntimeStaticArgument;

    let mut current = actual;
    let mut visited = HashSet::new();
    for _ in 0..64 {
        current = match current {
            RuntimeTypeRef::Base { pool, node } => match vm
                .typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                .map(|entry| &entry.form)
            {
                Some(TypeNode::ExactCase { enum_type, .. }) => RuntimeTypeRef::Base { pool, node: *enum_type },
                _ => current,
            },
            RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id) {
                Some(RuntimeOverlayTypeNode::ExactCase { enum_type, .. }) => *enum_type,
                _ => current,
            },
        };
        let current_class = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, current)?;
        if !visited.insert(current_class) {
            return None;
        }
        if current_class == target_origin {
            return inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, current)
                .is_some()
                .then_some(current);
        }
        let (pool, record) = inspect::declaration_record_for_class(&vm.typing_registry, current_class)?;
        let record_kind = record.kind;
        let superclass_template = record.superclass_template;
        let generic_signature = record.generic_signature;

        let parameters = generic_signature.and_then(|sig| {
            vm.typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.generic_signatures.get(sig.0 as usize))
                .map(|s| s.parameters.clone())
        });
        let bindings = if let Some(parameters) = parameters.filter(|params| !params.is_empty()) {
            let args = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, current)?;
            if args.len() != parameters.len() {
                return None;
            }
            let mut bindings = Vec::with_capacity(parameters.len());
            for (param, arg) in parameters.iter().zip(args) {
                let ty = match arg {
                    RuntimeStaticArgument::Term(ty) => ty,
                    RuntimeStaticArgument::DynamicType => vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Dynamic".into())),
                    RuntimeStaticArgument::RecordRow(_) | RuntimeStaticArgument::ValueParameter(_) | RuntimeStaticArgument::Value { .. } => return None,
                };
                bindings.push((param.clone(), ty));
            }
            bindings
        } else {
            // A non-generic declaration must have proper kind `Type`.
            let is_proper = vm
                .typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.kinds.get(record_kind.0 as usize))
                .is_some_and(|kind| matches!(kind.node, telos_type_meta::kind::KindNode::Type));
            if !is_proper {
                return None;
            }
            Vec::new()
        };

        if let Some(super_node) = superclass_template {
            let env = RuntimeTypeEnvironment::new(bindings);
            current = instantiate_reified_type_recipe(
                RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool, node: super_node }),
                &env,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )?;
        } else {
            let super_class = vm.heap.class(current_class).superclass?;
            let (super_pool, super_record) = inspect::declaration_record_for_class(&vm.typing_registry, super_class)?;
            let super_is_proper = vm
                .typing_registry
                .get_pool(super_pool)
                .and_then(|loaded| loaded.bundle.kinds.get(super_record.kind.0 as usize))
                .is_some_and(|kind| matches!(kind.node, telos_type_meta::kind::KindNode::Type));
            if !super_is_proper {
                return None;
            }
            current = RuntimeTypeRef::Base {
                pool: super_pool,
                node: super_record.form,
            };
        }
    }
    None
}

/// If `target` is a mixed-wildcard application (some `DynamicType` slots and
/// some concrete slots, such as `Pair<Int, Dynamic>`), fills its `DynamicType`
/// slots from the projected subject's corresponding arguments so canonical
/// `relation::subtype` can decide all concrete slots with exact declared variance.
fn fill_mixed_wildcard_target(vm: &mut VM, projected_actual: RuntimeTypeRef, target: RuntimeTypeRef) -> Option<RuntimeTypeRef> {
    use crate::typing::overlay::RuntimeStaticArgument;

    let target_args = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, target)?;
    let has_dynamic = target_args.iter().any(|arg| matches!(arg, RuntimeStaticArgument::DynamicType));
    if !has_dynamic {
        return None;
    }
    let actual_args = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, projected_actual)?;
    if actual_args.len() != target_args.len() {
        return None;
    }
    let origin = match target {
        RuntimeTypeRef::Base { pool, node } => match &vm.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
            TypeNode::Applied { origin, .. } => RuntimeTypeRef::Base { pool, node: *origin },
            _ => return None,
        },
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Applied { origin, .. } => *origin,
            _ => return None,
        },
    };
    let mut filled = Vec::with_capacity(target_args.len());
    for (target_arg, actual_arg) in target_args.into_iter().zip(actual_args) {
        if matches!(target_arg, RuntimeStaticArgument::DynamicType) {
            filled.push(actual_arg);
        } else {
            filled.push(target_arg);
        }
    }
    Some(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
        origin,
        arguments: filled.into_boxed_slice(),
    }))
}

fn check_applied_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef, viewer: Option<&ModuleId>) -> ReflectedMembership {
    let value = vm.unwrap_existential(value);
    if let Some(member) = refined_type_value_membership(vm, value, target) {
        return member;
    }
    if let Some(member) = interception_membership(vm, value, target) {
        return member;
    }
    if let Some(member) = native_option_membership(vm, value, target, viewer) {
        return member;
    }
    if let Some(member) = dynamic_application_membership(vm, value, target) {
        return member;
    }
    let actual = reify::runtime_type_of_value(vm, value);
    let target_origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target);
    let related = target_origin.is_some_and(|origin| value_in_class_ancestry(vm, value, origin));

    // A related runtime class may have lost its specialization or lack an
    // authoritative transitive superclass template chain. Do not ask the
    // subtype engine to refute a relationship from an erased or broken link.
    let comparison_actual = if let Some(origin) = target_origin
        && related
    {
        match project_applied_subject_to_target(vm, actual, origin) {
            Some(projected) => projected,
            None => return ReflectedMembership::Unavailable,
        }
    } else {
        actual
    };
    let comparison_target = if related {
        fill_mixed_wildcard_target(vm, comparison_actual, target).unwrap_or(target)
    } else {
        target
    };
    if inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, comparison_actual, comparison_target) {
        return ReflectedMembership::Member;
    }
    match relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, comparison_actual, comparison_target) {
        Some(true) => return ReflectedMembership::Member,
        Some(false) if !related => return ReflectedMembership::NotMember,
        Some(false) => {
            // Negative answers within the same family require closed,
            // precise evidence on both sides. In particular Dynamic argument
            // slots and unresolved nested terms must not be misread as a
            // semantic contradiction by the ordinary subtype relation.
            let env = RuntimeTypeEnvironment::new(Vec::new());
            let actual_ground = instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Closed(comparison_actual),
                &env,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            );
            let target_ground = instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Closed(comparison_target),
                &env,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            );
            return if actual_ground.is_some() && target_ground.is_some() {
                ReflectedMembership::NotMember
            } else {
                ReflectedMembership::Unavailable
            };
        }
        None => {}
    }

    let actual_origin = inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, actual);
    if let (Some(actual_origin), Some(target_origin)) = (actual_origin, target_origin) {
        let mut current = Some(actual_origin);
        while let Some(class) = current {
            if class == target_origin {
                return ReflectedMembership::Unavailable;
            }
            current = vm.heap.class(class).superclass;
        }
        if !related {
            return ReflectedMembership::NotMember;
        }
    }

    ReflectedMembership::Unavailable
}

/// Complete viewer-independent membership evidence. Stored on the original
/// type value's heap generation; no duplicate guest identity is introduced.
/// Bounds belong to the checked use site, not to this shared capability.
#[derive(Debug)]
pub(crate) struct RuntimeTestEvidence {
    target: RuntimeTypeRef,
    class_roots: Box<[ClassId]>,
}

impl RuntimeTestEvidence {
    pub(crate) fn target(&self) -> RuntimeTypeRef {
        self.target
    }

    pub(crate) fn class_roots(&self) -> &[ClassId] {
        &self.class_roots
    }
}

/// Transient use-site witness for a certified target and its checked bound.
/// Never serialize these VM-local handles directly.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RuntimeTestWitness {
    target: RuntimeTypeRef,
    bound: RuntimeTypeRef,
}

impl RuntimeTestWitness {
    #[cfg(test)]
    pub(crate) fn target(self) -> RuntimeTypeRef {
        self.target
    }

    pub(crate) fn bound(self) -> RuntimeTypeRef {
        self.bound
    }

    #[cfg(test)]
    pub(crate) fn admits(self, vm: &mut VM, value: Value) -> Result<bool, RuntimeError> {
        self.admits_with_viewer(vm, value, None)
    }

    pub(crate) fn admits_with_viewer(self, vm: &mut VM, value: Value, viewer: Option<&ModuleId>) -> Result<bool, RuntimeError> {
        decided_membership(reflected_value_membership_with_viewer(vm, value, self.target, viewer))
    }
}

fn decided_membership(result: ReflectedMembership) -> Result<bool, RuntimeError> {
    match result {
        ReflectedMembership::Member => Ok(true),
        ReflectedMembership::NotMember => Ok(false),
        ReflectedMembership::Unavailable => Err(RuntimeError::Message(
            "type-test target requires unavailable runtime membership evidence".into(),
        )),
    }
}

use telos_semantic::static_value::{RUNTIME_TEST_MAX_DEPTH, RUNTIME_TEST_MAX_STEPS as MAX_CERTIFY_STEPS};

/// Certifies that a static value node in `pool` is decided totally by
/// `value_matches_static_value_node` without ever returning `Unavailable`.
fn certify_total_static_value_node(vm: &VM, pool: MetadataPoolId, node_id: StaticValueNodeId, depth: usize, steps: &mut usize) -> Result<bool, RuntimeError> {
    if depth > RUNTIME_TEST_MAX_DEPTH || *steps >= MAX_CERTIFY_STEPS {
        return Ok(false);
    }
    *steps = steps.saturating_add(1);
    let loaded = vm
        .typing_registry
        .get_pool(pool)
        .ok_or_else(|| RuntimeError::Internal("missing test target metadata pool".into()))?;
    let entry = loaded
        .bundle
        .static_values
        .get(node_id.0 as usize)
        .ok_or_else(|| RuntimeError::Internal("invalid test target static value index".into()))?;
    match &entry.node {
        StaticValueNode::Unit
        | StaticValueNode::Bool(_)
        | StaticValueNode::Char(_)
        | StaticValueNode::Int(_)
        | StaticValueNode::FloatBits(_)
        | StaticValueNode::String(_)
        | StaticValueNode::Symbol(_) => Ok(true),
        StaticValueNode::SelectorPattern(encoded) => Ok(SelectorPattern::try_decode_pattern(encoded).is_ok()),
        StaticValueNode::Tuple(elements) | StaticValueNode::Sequence { elements, .. } => {
            for element in elements.iter() {
                if !certify_total_static_value_node(vm, pool, *element, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::LabeledTuple { positionals, labeled } => {
            for element in positionals.iter().chain(labeled.iter().map(|(_, value)| value)) {
                if !certify_total_static_value_node(vm, pool, *element, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::Record(fields) => {
            for (_, val_id) in fields.iter() {
                if !certify_total_static_value_node(vm, pool, *val_id, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::Pack { positionals, labeled } => {
            for val_id in positionals.iter() {
                if !certify_total_static_value_node(vm, pool, *val_id, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            for (_, val_id) in labeled.iter() {
                if !certify_total_static_value_node(vm, pool, *val_id, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::Data { owner, components, .. } => {
            if !vm.typing_registry.resolve_nominal(owner).is_some_and(|class| vm.heap.as_class(class).is_some()) {
                return Ok(false);
            }
            for (_, val_id) in components.iter() {
                if !certify_total_static_value_node(vm, pool, *val_id, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::Variant { variant, fields, .. } => {
            let Ok(owner_module) = from_stable_module(&variant.owner.module) else {
                return Ok(false);
            };
            let [owner_name] = variant.owner.path.as_ref() else {
                return Ok(false);
            };
            let Ok(expected_selector) = Selector::try_decode_exact(&variant.selector) else {
                return Ok(false);
            };
            let expected_variant = VariantId::new(
                telos_semantic::identity::DeclarationId::new(owner_module, owner_name.clone()),
                expected_selector,
            );
            if vm.adt_registry.variant_by_semantic(&expected_variant).is_none() {
                return Ok(false);
            }
            for (_, val_id) in fields.iter() {
                if !certify_total_static_value_node(vm, pool, *val_id, depth + 1, steps)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        StaticValueNode::Type(_) | StaticValueNode::StaticTerm(_) | StaticValueNode::Range(_) => Ok(false),
    }
}

fn certify_base_tuple_remainder(
    vm: &VM,
    pool: MetadataPoolId,
    remainder: AnonymousTupleRemainderRef,
    depth: usize,
    seen: &mut HashSet<RuntimeTypeRef>,
    steps: &mut usize,
) -> Result<bool, RuntimeError> {
    match remainder {
        AnonymousTupleRemainderRef::None | AnonymousTupleRemainderRef::Unconstrained => Ok(true),
        AnonymousTupleRemainderRef::Typed(node) => certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node }, depth + 1, seen, steps),
    }
}

/// Certifies an all-`Dynamic` generic application (such as `Box<Dynamic>`)
/// whose runtime membership is decided purely by origin class ancestry.
fn certify_total_dynamic_application(vm: &VM, target: RuntimeTypeRef) -> bool {
    let Some(arguments) = inspect::static_arguments(&vm.runtime_typing_context, &vm.typing_registry, target) else {
        return false;
    };
    if arguments.is_empty()
        || !arguments
            .iter()
            .all(|argument| matches!(argument, crate::typing::overlay::RuntimeStaticArgument::DynamicType))
    {
        return false;
    }
    inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, target).is_some_and(|origin| vm.heap.as_class(origin).is_some())
}

/// Certifies only the currently total fragment, not every ground type. The
/// same atom classifier and structural checks drive reflected execution.
/// Every union alternative and structural component must be certified, unlike
/// a single subject-specific membership query.
fn certify_total_target(vm: &VM, target: RuntimeTypeRef, depth: usize, seen: &mut HashSet<RuntimeTypeRef>) -> Result<bool, RuntimeError> {
    let mut steps = 0usize;
    certify_total_target_with_steps(vm, target, depth, seen, &mut steps)
}

fn certify_total_target_with_steps(
    vm: &VM,
    target: RuntimeTypeRef,
    depth: usize,
    seen: &mut HashSet<RuntimeTypeRef>,
    steps: &mut usize,
) -> Result<bool, RuntimeError> {
    if depth > RUNTIME_TEST_MAX_DEPTH || *steps >= MAX_CERTIFY_STEPS {
        return Ok(false);
    }
    *steps = steps.saturating_add(1);
    // Do not memoize admission: each expanded path contributes to the
    // shared ceiling, even if another path uses the same canonical node.
    // The set collects certified nodes for persistent class-root retention.
    let certified = match target {
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = vm
                .typing_registry
                .get_pool(pool)
                .ok_or_else(|| RuntimeError::Internal("missing test target metadata pool".into()))?;
            let entry = loaded
                .bundle
                .types
                .get(node.0 as usize)
                .ok_or_else(|| RuntimeError::Internal("invalid test target type index".into()))?;
            let kind = loaded
                .bundle
                .kinds
                .get(entry.kind.0 as usize)
                .ok_or_else(|| RuntimeError::Internal("invalid test target kind index".into()))?;
            if !matches!(kind.node, telos_type_meta::kind::KindNode::Type) {
                return Ok(false);
            }
            if let Some(atom) = MembershipAtom::from_base(vm, &entry.form) {
                atom.has_evidence(vm)
            } else {
                match &entry.form {
                    TypeNode::Exact(val_node) => certify_total_static_value_node(vm, pool, *val_node, depth + 1, steps)?,
                    TypeNode::Union(members) | TypeNode::Intersection(members) => {
                        for member in members.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: *member }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    TypeNode::Tuple(elements) => {
                        for elem in elements.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: elem.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    TypeNode::OpenTuple(open) => {
                        for elem in open.elements.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: elem.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        certify_base_tuple_remainder(vm, pool, open.positional_remainder, depth, seen, steps)?
                            && certify_base_tuple_remainder(vm, pool, open.labeled_remainder, depth, seen, steps)?
                    }
                    TypeNode::Pack(pack) => {
                        for elem in pack.elements.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: elem.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        certify_base_tuple_remainder(vm, pool, pack.positional_remainder, depth, seen, steps)?
                            && certify_base_tuple_remainder(vm, pool, pack.labeled_remainder, depth, seen, steps)?
                    }
                    TypeNode::Record(fields) => {
                        for field in fields.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    TypeNode::AnonymousRecord(anon) => {
                        for field in anon.fields.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        match anon.remainder {
                            AnonymousRecordRemainderRef::Unconstrained => true,
                            AnonymousRecordRemainderRef::Typed(val_node) => {
                                certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: val_node }, depth + 1, seen, steps)?
                            }
                            AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                                certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: key_type }, depth + 1, seen, steps)?
                            }
                            AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                                certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: key_type }, depth + 1, seen, steps)?
                                    && certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: value_type }, depth + 1, seen, steps)?
                            }
                        }
                    }
                    TypeNode::GeneralRecord(gen_rec) => {
                        for field in gen_rec.fields.iter() {
                            if !certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        match gen_rec.tail {
                            GeneralRecordTailRef::Closed => true,
                            GeneralRecordTailRef::Parameter(_) => false,
                            GeneralRecordTailRef::AnonymousUnconstrained { key_type } => {
                                certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: key_type }, depth + 1, seen, steps)?
                            }
                            GeneralRecordTailRef::AnonymousTyped { key_type, value_type } => {
                                certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: key_type }, depth + 1, seen, steps)?
                                    && certify_total_target_with_steps(vm, RuntimeTypeRef::Base { pool, node: value_type }, depth + 1, seen, steps)?
                            }
                        }
                    }
                    TypeNode::Applied { .. } => certify_total_dynamic_application(vm, target),
                    _ => false,
                }
            }
        }
        RuntimeTypeRef::Overlay(id) => {
            let node = vm
                .runtime_typing_context
                .overlay
                .type_node(id)
                .ok_or_else(|| RuntimeError::Internal("invalid test target overlay index".into()))?;
            if let Some(atom) = MembershipAtom::from_overlay(node) {
                if let MembershipAtom::Nominal(Some(class)) = atom {
                    // A class object may represent an entire generic instance
                    // family. Do not treat its erased origin as a proper
                    // nominal specialization. Require canonical declaration
                    // metadata for this initial nongeneric fragment.
                    let Some((pool, record)) = inspect::declaration_record_for_class(&vm.typing_registry, class) else {
                        return Ok(false);
                    };
                    let kind = vm
                        .typing_registry
                        .get_pool(pool)
                        .and_then(|loaded| loaded.bundle.kinds.get(record.kind.0 as usize))
                        .ok_or_else(|| RuntimeError::Internal("invalid class target kind index".into()))?;
                    if !matches!(kind.node, telos_type_meta::kind::KindNode::Type) {
                        return Ok(false);
                    }
                }
                atom.has_evidence(vm)
            } else {
                match node {
                    RuntimeOverlayTypeNode::Union(members) | RuntimeOverlayTypeNode::Intersection(members) => {
                        for member in members.iter() {
                            if !certify_total_target_with_steps(vm, *member, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    RuntimeOverlayTypeNode::Tuple(elements) | RuntimeOverlayTypeNode::Pack(elements) => {
                        for elem in elements.iter() {
                            if !certify_total_target_with_steps(vm, elem.ty, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    RuntimeOverlayTypeNode::OpenTuple {
                        elements,
                        positional_remainder,
                        labeled_remainder,
                    }
                    | RuntimeOverlayTypeNode::OpenPack {
                        elements,
                        positional_remainder,
                        labeled_remainder,
                    } => {
                        for elem in elements.iter() {
                            if !certify_total_target_with_steps(vm, elem.ty, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        let pos_ok = match positional_remainder {
                            crate::typing::overlay::RuntimePackRemainder::None | crate::typing::overlay::RuntimePackRemainder::Unconstrained => true,
                            crate::typing::overlay::RuntimePackRemainder::Typed(ty) => certify_total_target_with_steps(vm, *ty, depth + 1, seen, steps)?,
                        };
                        let lab_ok = match labeled_remainder {
                            crate::typing::overlay::RuntimePackRemainder::None | crate::typing::overlay::RuntimePackRemainder::Unconstrained => true,
                            crate::typing::overlay::RuntimePackRemainder::Typed(ty) => certify_total_target_with_steps(vm, *ty, depth + 1, seen, steps)?,
                        };
                        pos_ok && lab_ok
                    }
                    RuntimeOverlayTypeNode::Record(fields) => {
                        for field in fields.iter() {
                            if !certify_total_target_with_steps(vm, field.ty, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        true
                    }
                    RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                        for field in fields.iter() {
                            if !certify_total_target_with_steps(vm, field.ty, depth + 1, seen, steps)? {
                                return Ok(false);
                            }
                        }
                        match remainder {
                            crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: None } => true,
                            crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: Some(k) } => {
                                certify_total_target_with_steps(vm, *k, depth + 1, seen, steps)?
                            }
                            crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type: None, value_type } => {
                                certify_total_target_with_steps(vm, *value_type, depth + 1, seen, steps)?
                            }
                            crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type: Some(k), value_type } => {
                                certify_total_target_with_steps(vm, *k, depth + 1, seen, steps)?
                                    && certify_total_target_with_steps(vm, *value_type, depth + 1, seen, steps)?
                            }
                        }
                    }
                    RuntimeOverlayTypeNode::Applied { .. } => certify_total_dynamic_application(vm, target),
                    _ => false,
                }
            }
        }
    };
    if certified {
        seen.insert(target);
    }
    Ok(certified)
}

/// Admit an actual reified value against an already checked, VM-owned bound.
/// Unsupported testability is a normal refusal; malformed handles and failed
/// bound authority are errors, not evidence of nonmembership.
pub(crate) fn admit_runtime_test_value(vm: &mut VM, value: Value, bound: RuntimeTypeRef) -> Result<Option<RuntimeTestWitness>, RuntimeError> {
    let actual = reified_value_denotation(vm, value).ok_or_else(|| RuntimeError::Internal("test carrier has no type denotation".into()))?;
    let owner = actual
        .owner(vm)
        .ok_or_else(|| RuntimeError::Internal("test carrier has no typing context".into()))?;
    if let RuntimeTypeRef::Overlay(id) = actual.ty {
        if owner.overlay.type_node(id).is_none() {
            return Err(RuntimeError::Internal("invalid test carrier overlay index".into()));
        }
    }
    if actual.context.is_some() {
        if !owner.can(crate::typing::TypingCapability::ValidateRuntimeValues) {
            return Err(RuntimeError::Message("typing capability denied: VALIDATE_RUNTIME_VALUES".into()));
        }
        // Context-local overlays require explicit canonical relocation before
        // they may enter the VM's membership lane, even with validation authority.
        if matches!(actual.ty, RuntimeTypeRef::Overlay(_)) {
            return Ok(None);
        }
    }

    if !certify_total_target(vm, actual.ty, 0, &mut HashSet::new())? {
        return Ok(None);
    }
    checked_test_witness(vm, actual.ty, bound).map(Some)
}

// Carrier bounds are closed reified denotations, not fully precise generic
// instantiations. Explicit wildcard slots are valid; missing frame evidence
// and unresolved parameters remain errors.
fn ground_test_bound(vm: &mut VM, bound: RuntimeTypeRef) -> Result<RuntimeTypeRef, RuntimeError> {
    let env = RuntimeTypeEnvironment::new(Vec::new());
    let bound = instantiate_reified_type_recipe(RuntimeTypeRecipe::Closed(bound), &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Internal("test carrier bound is not ground".into()))?;
    {
        let mut adapter = relation::RuntimeTypes::new(&vm.runtime_typing_context, &vm.typing_registry);
        let bound_id = adapter
            .ty(bound)
            .ok_or_else(|| RuntimeError::Internal("test carrier bound is unavailable".into()))?;
        if adapter.store.kind_of(bound_id) != telos_semantic::types::KindId::TYPE {
            return Err(RuntimeError::Internal("test carrier bound is not a proper type".into()));
        }
    }
    Ok(bound)
}

fn checked_test_witness(vm: &mut VM, target: RuntimeTypeRef, bound: RuntimeTypeRef) -> Result<RuntimeTestWitness, RuntimeError> {
    let bound = ground_test_bound(vm, bound)?;
    match relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, target, bound) {
        Some(true) => Ok(RuntimeTestWitness { target, bound }),
        Some(false) => Err(RuntimeError::Internal("test carrier denotation violates its checked bound".into())),
        None => Err(RuntimeError::Internal("test carrier bound evidence is unavailable".into())),
    }
}

/// Persist a successful admission without replacing the original descriptor.
/// Every retained nominal root was reached by the total-target proof, rather
/// than by a partial general-purpose descriptor projection.
fn persist_test_witness(vm: &mut VM, carrier: Value, witness: RuntimeTestWitness) -> Result<(), RuntimeError> {
    let object = carrier.as_obj().ok_or_else(|| RuntimeError::Internal("missing test carrier object".into()))?;
    let actual = reified_value_denotation(vm, carrier).ok_or_else(|| RuntimeError::Internal("missing test carrier denotation".into()))?;
    if actual.ty != witness.target {
        return Err(RuntimeError::Internal("test carrier denotation changed during admission".into()));
    }
    if let Some(previous) = vm.heap.runtime_test_evidence(object) {
        if previous.target() != witness.target {
            return Err(RuntimeError::Internal("inconsistent retained test evidence".into()));
        }
        return Ok(());
    }
    let mut certified = HashSet::new();
    if !certify_total_target(vm, witness.target, 0, &mut certified)? {
        return Err(RuntimeError::Internal("admitted test target lost its evidence".into()));
    }
    let mut classes = certified
        .into_iter()
        // All-Dynamic applications are certified through their nominal origin.
        // Retain that class even though the applied node is not itself nominal.
        .filter_map(|ty| inspect::nominal_origin_class(&vm.runtime_typing_context, &vm.typing_registry, ty))
        .collect::<Vec<_>>();
    classes.sort_unstable_by_key(|class| class.to_opaque_u64());
    classes.dedup();
    vm.heap.retain_runtime_test_evidence(
        object,
        RuntimeTestEvidence {
            target: witness.target,
            class_roots: classes.into_boxed_slice(),
        },
    );
    Ok(())
}

/// Consume a first-class capability. A descriptor is not implicitly testable
/// merely because its type happens to be supported; admission must have run.
/// Canonical class objects have implicit Meta authority for the supported
/// nongeneric fragment. Bound covariance is checked at each use.
pub(crate) fn runtime_test_witness(vm: &mut VM, carrier: Value, bound: RuntimeTypeRef) -> Result<RuntimeTestWitness, RuntimeError> {
    let object = carrier.as_obj().ok_or_else(|| RuntimeError::Internal("invalid runtime test carrier".into()))?;
    if let Some(evidence) = vm.heap.runtime_test_evidence(object) {
        let target = evidence.target();
        let actual = reified_value_denotation(vm, carrier).ok_or_else(|| RuntimeError::Internal("test carrier denotation is unavailable".into()))?;
        if actual.ty != target {
            return Err(RuntimeError::Internal("retained test evidence does not match denotation".into()));
        }
        return checked_test_witness(vm, target, bound);
    }
    if vm.heap.as_class(object).is_some() {
        let witness = admit_runtime_test_value(vm, carrier, bound)?
            .ok_or_else(|| RuntimeError::Message("class instance-family membership evidence is unavailable".into()))?;
        persist_test_witness(vm, carrier, witness)?;
        return Ok(witness);
    }
    Err(RuntimeError::Message("runtime type value has not acquired TestOf evidence".into()))
}

/// Internal operation bridge, to be consumed by compiler-certified lowering.
#[cfg(test)]
pub(crate) fn runtime_test_admits(vm: &mut VM, carrier: Value, bound: RuntimeTypeRef, value: Value) -> Result<bool, RuntimeError> {
    runtime_test_admits_with_viewer(vm, carrier, bound, value, None)
}

pub(crate) fn runtime_test_admits_with_viewer(
    vm: &mut VM,
    carrier: Value,
    bound: RuntimeTypeRef,
    value: Value,
    viewer: Option<&ModuleId>,
) -> Result<bool, RuntimeError> {
    runtime_test_witness(vm, carrier, bound)?.admits_with_viewer(vm, value, viewer)
}

/// Build an exactly specialized native Option, including None.
///
/// The caller supplies an authenticated, ground payload type and is
/// responsible for establishing that any payload inhabits it. The type is
/// never inferred from the value. Root the payload until construction ends:
/// enum registration may grow new execution paths, and nested Some may need
/// an allocated carrier.
pub(crate) fn build_exact_option(vm: &mut VM, payload_type: RuntimeTypeRef, payload: Option<Value>) -> Result<Value, RuntimeError> {
    let root_depth = vm.temp_root_depth();
    if let Some(value) = payload {
        vm.push_temp_root(value);
    }
    let result = build_exact_option_rooted(vm, payload_type, payload);
    vm.truncate_temp_roots(root_depth);
    result
}

fn build_exact_option_rooted(vm: &mut VM, payload_type: RuntimeTypeRef, payload: Option<Value>) -> Result<Value, RuntimeError> {
    use crate::typing::overlay::RuntimeStaticArgument;
    let owner = telos_semantic::core_surface::CoreDeclarationIds::default().option;
    vm.ensure_canonical_universe_enum_registered(&owner)?;
    let enum_id = vm
        .adt_registry
        .enum_by_declaration(&owner)
        .ok_or_else(|| RuntimeError::Internal("canonical Option enum is unavailable".into()))?;
    let option_class = vm
        .adt_registry
        .enum_descriptor(enum_id)
        .ok_or_else(|| RuntimeError::Internal("canonical Option descriptor is unavailable".into()))?
        .root_class;
    let origin = inspect::nominal_overlay(&mut vm.runtime_typing_context, option_class);
    let exact_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
        origin,
        arguments: Box::new([RuntimeStaticArgument::Term(payload_type)]),
    });
    let specialization = vm.adt_registry.get_or_register_specialization(enum_id, exact_type);
    match payload {
        Some(value) => vm.wrap_some_value(value, Some(specialization)),
        None => Ok(Value::none_with_specialization(specialization)),
    }
}

/// Execute the internal asTest operation using the checked result classifier
/// recipe. Validate the exact canonical TestOf<B> identity before publishing
/// evidence, including on the None path. No selector can authorize this call.
pub(crate) fn runtime_test_as_test(vm: &mut VM, carrier: Value, bound: RuntimeTypeRef, result_carrier: RuntimeTypeRef) -> Result<Value, RuntimeError> {
    let bound = ground_test_bound(vm, bound)?;
    let result_carrier = ground_test_bound(vm, result_carrier)?;
    {
        let mut adapter = relation::RuntimeTypes::new(&vm.runtime_typing_context, &vm.typing_registry);
        let actual = adapter
            .ty(result_carrier)
            .ok_or_else(|| RuntimeError::Internal("missing asTest result classifier".into()))?;
        let expected_bound = adapter.ty(bound).ok_or_else(|| RuntimeError::Internal("missing asTest result bound".into()))?;
        if telos_semantic::types::classifier::exact_test_of_bound(&adapter.store, actual) != Some(expected_bound) {
            return Err(RuntimeError::Internal(
                "asTest result must be canonical TestOf<B> with the checked bound".into(),
            ));
        }
    }
    let Some(witness) = admit_runtime_test_value(vm, carrier, bound)? else {
        return build_exact_option(vm, result_carrier, None);
    };
    let result = build_exact_option(vm, result_carrier, Some(carrier))?;
    persist_test_witness(vm, carrier, witness)?;
    Ok(result)
}

/// The admitted subject is returned unchanged in Some<B>, not coerced or
/// reconstructed. Nonmembership constructs the same specialized Option<B>.
#[cfg(test)]
pub(crate) fn runtime_test_narrow(vm: &mut VM, carrier: Value, bound: RuntimeTypeRef, value: Value) -> Result<Value, RuntimeError> {
    runtime_test_narrow_with_viewer(vm, carrier, bound, value, None)
}

pub(crate) fn runtime_test_narrow_with_viewer(
    vm: &mut VM,
    carrier: Value,
    bound: RuntimeTypeRef,
    value: Value,
    viewer: Option<&ModuleId>,
) -> Result<Value, RuntimeError> {
    let witness = runtime_test_witness(vm, carrier, bound)?;
    let payload = witness.admits_with_viewer(vm, value, viewer)?.then_some(value);
    build_exact_option(vm, witness.bound(), payload)
}

/// Attaches persistent `TestOf<Any>` runtime testability evidence to a newly
/// materialized static `TestOf` carrier descriptor or class object.
pub(crate) fn certify_runtime_descriptor_as_test(vm: &mut VM, carrier: Value) -> Result<(), RuntimeError> {
    let any_ref = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
    let witness = admit_runtime_test_value(vm, carrier, any_ref)?
        .ok_or_else(|| RuntimeError::Message("materialized static TestOf carrier is not runtime-testable".into()))?;
    persist_test_witness(vm, carrier, witness)
}

/// Frame-aware execution of canonical `SubtypeOf<B>.asTest`.
pub(crate) fn value_as_test_carrier(
    vm: &mut VM,
    carrier: Value,
    spec: &RuntimeTestCarrierSpec,
    environment: RuntimeTypeEnvironmentId,
) -> Result<Value, RuntimeError> {
    let env = vm
        .runtime_type_environments
        .get(environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("missing carrier operation frame environment".into()))?;
    let bound = instantiate_reified_type_recipe(spec.bound, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("asTest bound has no ground runtime witness in this frame".into()))?;
    let result_recipe = spec
        .result_carrier
        .ok_or_else(|| RuntimeError::Internal("asTest carrier spec is missing result classifier recipe".into()))?;
    let result_carrier = instantiate_reified_type_recipe(result_recipe, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("asTest result classifier has no ground runtime witness in this frame".into()))?;
    runtime_test_as_test(vm, carrier, bound, result_carrier)
}

/// Frame-aware execution of canonical `TestOf<B>.admits(_)` and runtime-selected `is` / `is not`.
pub(crate) fn value_admits_carrier(
    vm: &mut VM,
    carrier: Value,
    subject: Value,
    spec: &RuntimeTestCarrierSpec,
    environment: RuntimeTypeEnvironmentId,
) -> Result<bool, RuntimeError> {
    let env = vm
        .runtime_type_environments
        .get(environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("missing carrier operation frame environment".into()))?;
    let bound = instantiate_reified_type_recipe(spec.bound, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("test carrier bound has no ground runtime witness in this frame".into()))?;
    runtime_test_admits_with_viewer(vm, carrier, bound, subject, Some(&spec.viewer))
}

/// Frame-aware execution of canonical `TestOf<B>.narrow(_)`.
pub(crate) fn value_narrow_carrier(
    vm: &mut VM,
    carrier: Value,
    subject: Value,
    spec: &RuntimeTestCarrierSpec,
    environment: RuntimeTypeEnvironmentId,
) -> Result<Value, RuntimeError> {
    let env = vm
        .runtime_type_environments
        .get(environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("missing carrier operation frame environment".into()))?;
    let bound = instantiate_reified_type_recipe(spec.bound, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("narrow bound has no ground runtime witness in this frame".into()))?;
    runtime_test_narrow_with_viewer(vm, carrier, bound, subject, Some(&spec.viewer))
}

/// Checks one retained reflection value against a reified generic target.
pub(crate) fn reflected_value_membership(vm: &mut VM, value: Value, target: RuntimeTypeRef) -> ReflectedMembership {
    reflected_value_membership_with_viewer(vm, value, target, None)
}

/// Executes a compiler-certified generic type test in the active frame.
/// Missing or erased witnesses fail explicitly before a Boolean is published.
pub(crate) fn value_satisfies_reified(
    vm: &mut VM,
    value: Value,
    spec: &ReifiedTypeTestSpec,
    environment: RuntimeTypeEnvironmentId,
) -> Result<bool, RuntimeError> {
    let env = vm
        .runtime_type_environments
        .get(environment)
        .cloned()
        .ok_or_else(|| RuntimeError::Internal("missing type-test frame environment".into()))?;
    let target = instantiate_ground_type_recipe(spec.target, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
        .ok_or_else(|| RuntimeError::Message("type-test target has no ground runtime witness in this frame".into()))?;
    decided_membership(reflected_value_membership_with_viewer(vm, value, target, Some(&spec.viewer)))
}

fn collect_recipes_from_row(row: &SurfaceRowSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    for entry in row.entries.iter() {
        for arm in entry.arms.iter() {
            for param in arm.parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(&arm.return_type, out);
        }
    }
    for rest in row.rest_entries.iter() {
        for arm in rest.arms.iter() {
            for param in arm.parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(&arm.return_type, out);
        }
    }
}

fn collect_recipes_from_record(rec: &SurfaceRecordSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    for field in rec.fields.iter() {
        collect_recipes_from_term(&field.ty, out);
    }
    match &rec.tail {
        SurfaceRecordTailSpec::Closed => {}
        SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => collect_recipes_from_term(key_type, out),
        SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => {
            collect_recipes_from_term(key_type, out);
            collect_recipes_from_term(value_type, out);
        }
    }
}

fn collect_recipes_from_static_value(val: &SurfaceStaticValueSpec, out: &mut HashSet<RuntimeTypeRecipe>) {
    match val {
        SurfaceStaticValueSpec::Unit
        | SurfaceStaticValueSpec::Bool(_)
        | SurfaceStaticValueSpec::Char(_)
        | SurfaceStaticValueSpec::Int(_)
        | SurfaceStaticValueSpec::FloatBits(_)
        | SurfaceStaticValueSpec::String(_)
        | SurfaceStaticValueSpec::Symbol(_)
        | SurfaceStaticValueSpec::SelectorPattern(_) => {}
        SurfaceStaticValueSpec::Type(term) => collect_recipes_from_term(term, out),
        SurfaceStaticValueSpec::Tuple(elems) => {
            for e in elems.iter() {
                collect_recipes_from_static_value(e, out);
            }
        }
        SurfaceStaticValueSpec::Sequence { result_type, elements } => {
            collect_recipes_from_term(result_type, out);
            for e in elements.iter() {
                collect_recipes_from_static_value(e, out);
            }
        }
        SurfaceStaticValueSpec::Record(fields) => {
            for (_, v) in fields.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Data { result_type, components, .. } => {
            collect_recipes_from_term(result_type, out);
            for (_, v) in components.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Variant { result_type, fields, .. } => {
            collect_recipes_from_term(result_type, out);
            for (_, v) in fields.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
        SurfaceStaticValueSpec::Pack { positionals, labeled } => {
            for p in positionals.iter() {
                collect_recipes_from_static_value(p, out);
            }
            for (_, v) in labeled.iter() {
                collect_recipes_from_static_value(v, out);
            }
        }
    }
}

fn collect_recipes_from_term(term: &SurfaceTypeTerm, out: &mut HashSet<RuntimeTypeRecipe>) {
    match term {
        SurfaceTypeTerm::Reified(recipe) => {
            out.insert(*recipe);
        }
        SurfaceTypeTerm::Surface(row) => collect_recipes_from_row(row, out),
        SurfaceTypeTerm::RecursiveSelf(_) => {}
        SurfaceTypeTerm::Applied { origin, arguments } => {
            collect_recipes_from_term(origin, out);
            for arg in arguments.iter() {
                match arg {
                    SurfaceStaticArgument::Term(t) => collect_recipes_from_term(t, out),
                    SurfaceStaticArgument::RecordRow(r) => collect_recipes_from_record(r, out),
                    SurfaceStaticArgument::Value(v) => collect_recipes_from_static_value(v, out),
                }
            }
        }
        SurfaceTypeTerm::ExactCase { enum_type, .. } => collect_recipes_from_term(enum_type, out),
        SurfaceTypeTerm::Union(members) => {
            for m in members.iter() {
                collect_recipes_from_term(m, out);
            }
        }
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for elem in elements.iter() {
                collect_recipes_from_term(&elem.ty, out);
            }
            if let SurfaceTupleRemainderSpec::Typed(rem) = positional_remainder {
                collect_recipes_from_term(rem, out);
            }
            if let SurfaceTupleRemainderSpec::Typed(rem) = labeled_remainder {
                collect_recipes_from_term(rem, out);
            }
        }
        SurfaceTypeTerm::Record(rec) => collect_recipes_from_record(rec, out),
        SurfaceTypeTerm::Callable { parameters, return_type } => {
            for param in parameters.iter() {
                collect_recipes_from_term(&param.ty, out);
            }
            collect_recipes_from_term(return_type, out);
        }
    }
}

impl SurfaceTestSpec {
    /// Remaps every embedded [`RuntimeTypeRecipe`] pool reference inside the spec.
    pub(crate) fn remap_recipes(&mut self, mut map: impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
        for recipe in self.reified.iter_mut() {
            *recipe = map(*recipe);
        }
        for row in self.surfaces.iter_mut() {
            remap_recipes_in_row(row, &mut map);
        }
        for term in self.terms.iter_mut() {
            remap_recipes_in_term(term, &mut map);
        }
    }
}

fn remap_recipes_in_arm(arm: &mut SurfaceArmSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for param in arm.parameters.iter_mut() {
        remap_recipes_in_term(&mut param.ty, map);
    }
    remap_recipes_in_term(&mut arm.return_type, map);
}

fn remap_recipes_in_row(row: &mut SurfaceRowSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for entry in row.entries.iter_mut() {
        for arm in entry.arms.iter_mut() {
            remap_recipes_in_arm(arm, map);
        }
    }
    for rest in row.rest_entries.iter_mut() {
        for arm in rest.arms.iter_mut() {
            remap_recipes_in_arm(arm, map);
        }
    }
}

fn remap_recipes_in_record(rec: &mut SurfaceRecordSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    for field in rec.fields.iter_mut() {
        remap_recipes_in_term(&mut field.ty, map);
    }
    match &mut rec.tail {
        SurfaceRecordTailSpec::Closed => {}
        SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => remap_recipes_in_term(key_type, map),
        SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => {
            remap_recipes_in_term(key_type, map);
            remap_recipes_in_term(value_type, map);
        }
    }
}

fn remap_recipes_in_static_value(val: &mut SurfaceStaticValueSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    match val {
        SurfaceStaticValueSpec::Unit
        | SurfaceStaticValueSpec::Bool(_)
        | SurfaceStaticValueSpec::Char(_)
        | SurfaceStaticValueSpec::Int(_)
        | SurfaceStaticValueSpec::FloatBits(_)
        | SurfaceStaticValueSpec::String(_)
        | SurfaceStaticValueSpec::Symbol(_)
        | SurfaceStaticValueSpec::SelectorPattern(_) => {}
        SurfaceStaticValueSpec::Type(term) => remap_recipes_in_term(term, map),
        SurfaceStaticValueSpec::Tuple(elems) => {
            for e in elems.iter_mut() {
                remap_recipes_in_static_value(e, map);
            }
        }
        SurfaceStaticValueSpec::Sequence { result_type, elements } => {
            remap_recipes_in_term(result_type, map);
            for e in elements.iter_mut() {
                remap_recipes_in_static_value(e, map);
            }
        }
        SurfaceStaticValueSpec::Record(fields) => {
            for (_, v) in fields.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Data { result_type, components, .. } => {
            remap_recipes_in_term(result_type, map);
            for (_, v) in components.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Variant { result_type, fields, .. } => {
            remap_recipes_in_term(result_type, map);
            for (_, v) in fields.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
        SurfaceStaticValueSpec::Pack { positionals, labeled } => {
            for p in positionals.iter_mut() {
                remap_recipes_in_static_value(p, map);
            }
            for (_, v) in labeled.iter_mut() {
                remap_recipes_in_static_value(v, map);
            }
        }
    }
}

fn remap_recipes_in_remainder(rem: &mut SurfaceTupleRemainderSpec, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    if let SurfaceTupleRemainderSpec::Typed(term) = rem {
        remap_recipes_in_term(term, map);
    }
}

fn remap_recipes_in_term(term: &mut SurfaceTypeTerm, map: &mut impl FnMut(RuntimeTypeRecipe) -> RuntimeTypeRecipe) {
    match term {
        SurfaceTypeTerm::Reified(recipe) => *recipe = map(*recipe),
        SurfaceTypeTerm::Surface(row) => remap_recipes_in_row(row, map),
        SurfaceTypeTerm::RecursiveSelf(_) => {}
        SurfaceTypeTerm::Applied { origin, arguments } => {
            remap_recipes_in_term(origin, map);
            for arg in arguments.iter_mut() {
                match arg {
                    SurfaceStaticArgument::Term(t) => remap_recipes_in_term(t, map),
                    SurfaceStaticArgument::RecordRow(r) => remap_recipes_in_record(r, map),
                    SurfaceStaticArgument::Value(v) => remap_recipes_in_static_value(v, map),
                }
            }
        }
        SurfaceTypeTerm::ExactCase { enum_type, .. } => remap_recipes_in_term(enum_type, map),
        SurfaceTypeTerm::Union(members) => {
            for m in members.iter_mut() {
                remap_recipes_in_term(m, map);
            }
        }
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for elem in elements.iter_mut() {
                remap_recipes_in_term(&mut elem.ty, map);
            }
            remap_recipes_in_remainder(positional_remainder, map);
            remap_recipes_in_remainder(labeled_remainder, map);
        }
        SurfaceTypeTerm::Record(rec) => remap_recipes_in_record(rec, map),
        SurfaceTypeTerm::Callable { parameters, return_type } => {
            for param in parameters.iter_mut() {
                remap_recipes_in_term(&mut param.ty, map);
            }
            remap_recipes_in_term(return_type, map);
        }
    }
}

fn surface_tuple_remainder(rem: &SurfaceTupleRemainderSpec) -> ProductRemainder<SurfaceTypeTerm> {
    match rem {
        SurfaceTupleRemainderSpec::None => ProductRemainder::None,
        SurfaceTupleRemainderSpec::Unconstrained => ProductRemainder::Unconstrained,
        SurfaceTupleRemainderSpec::Typed(ty) => ProductRemainder::Typed((**ty).clone()),
    }
}

fn value_matches_surface_term(
    vm: &mut VM,
    value: Value,
    term: &SurfaceTypeTerm,
    resolved_recipes: &HashMap<RuntimeTypeRecipe, RuntimeTypeRef>,
    viewer: &ModuleId,
) -> ReflectedMembership {
    match term {
        SurfaceTypeTerm::Reified(recipe) => {
            let Some(&target) = resolved_recipes.get(recipe) else {
                return ReflectedMembership::Unavailable;
            };
            reflected_value_membership_with_viewer(vm, value, target, Some(viewer))
        }
        SurfaceTypeTerm::Surface(row) => {
            let actual = reify::runtime_type_of_value(vm, value);
            let value_class = value.class(vm);
            let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
            match relation::value_satisfies_surface_row_spec(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                value_class,
                class_side_target,
                row,
                resolved_recipes,
                Some(viewer),
            ) {
                Some(matched) => ReflectedMembership::from_bool(matched),
                None => ReflectedMembership::Unavailable,
            }
        }
        SurfaceTypeTerm::RecursiveSelf(_) => ReflectedMembership::Unavailable,
        SurfaceTypeTerm::Union(members) => any_membership(members.iter(), |member| value_matches_surface_term(vm, value, member, resolved_recipes, viewer)),
        SurfaceTypeTerm::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            let expected: Vec<(Option<Box<str>>, SurfaceTypeTerm)> = elements.iter().map(|e| (e.label.clone(), e.ty.clone())).collect();
            check_structural_product(
                vm,
                value,
                ProductKind::Tuple,
                &expected,
                surface_tuple_remainder(positional_remainder),
                surface_tuple_remainder(labeled_remainder),
                |vm, v, sub_term| value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer),
            )
        }
        SurfaceTypeTerm::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            let expected: Vec<(Option<Box<str>>, SurfaceTypeTerm)> = elements.iter().map(|e| (e.label.clone(), e.ty.clone())).collect();
            check_structural_product(
                vm,
                value,
                ProductKind::Pack,
                &expected,
                surface_tuple_remainder(positional_remainder),
                surface_tuple_remainder(labeled_remainder),
                |vm, v, sub_term| value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer),
            )
        }
        SurfaceTypeTerm::Record(rec) => {
            let fields: Vec<(FieldKey, SurfaceTypeTerm, bool)> = rec.fields.iter().map(|f| (f.key.clone(), f.ty.clone(), f.optional)).collect();
            let tail = match &rec.tail {
                SurfaceRecordTailSpec::Closed => RecordTailCheck::Closed,
                SurfaceRecordTailSpec::AnonymousUnconstrained { key_type } => RecordTailCheck::Unconstrained {
                    key_type: Some((**key_type).clone()),
                },
                SurfaceRecordTailSpec::AnonymousTyped { key_type, value_type } => RecordTailCheck::Typed {
                    key_type: Some((**key_type).clone()),
                    value_type: (**value_type).clone(),
                },
            };
            check_structural_record(vm, value, &fields, tail, |vm, v, sub_term| {
                value_matches_surface_term(vm, v, sub_term, resolved_recipes, viewer)
            })
        }
        SurfaceTypeTerm::Callable { .. } => check_callable_membership(vm, value, CallableCheckTarget::Surface { term, resolved_recipes }, Some(viewer)),
        SurfaceTypeTerm::Applied { .. } | SurfaceTypeTerm::ExactCase { .. } => {
            let actual = reify::runtime_type_of_value(vm, value);
            match relation::runtime_type_satisfies_surface_term(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                term,
                resolved_recipes,
                Some(viewer),
            ) {
                Some(matched) => ReflectedMembership::from_bool(matched),
                None => ReflectedMembership::Unavailable,
            }
        }
    }
}

/// Returns whether `value` satisfies `spec` (`REIFY-TYPETEST`:
/// `TypeDescriptor.of(value).surface(viewedFrom: viewer) <: P`, nominal union
/// ancestry, mixed reified subterms, or surface-bearing compound types).
/// Never dispatches a user `is` selector.
pub(crate) fn value_satisfies_surface(vm: &mut VM, value: Value, spec: &SurfaceTestSpec, environment: RuntimeTypeEnvironmentId) -> Result<bool, RuntimeError> {
    let mut recipes = HashSet::new();
    for recipe in spec.reified.iter() {
        recipes.insert(*recipe);
    }
    for row in spec.surfaces.iter() {
        collect_recipes_from_row(row, &mut recipes);
    }
    for term in spec.terms.iter() {
        collect_recipes_from_term(term, &mut recipes);
    }

    let mut resolved_recipes = HashMap::with_capacity(recipes.len());
    if !recipes.is_empty() {
        let env = vm
            .runtime_type_environments
            .get(environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("missing type-test frame environment".into()))?;
        for recipe in recipes {
            let resolved = instantiate_ground_type_recipe(recipe, &env, &mut vm.runtime_typing_context, &vm.typing_registry)
                .ok_or_else(|| RuntimeError::Message("type-test target has no ground runtime witness in this frame".into()))?;
            resolved_recipes.insert(recipe, resolved);
        }
    }

    for decl in spec.classes.iter() {
        if let Some(class_id) = vm.typing_registry.resolve_nominal(decl)
            && value_in_class_ancestry(vm, value, class_id)
        {
            return Ok(true);
        }
    }

    let mut saw_unavailable = false;
    for recipe in spec.reified.iter() {
        let target = resolved_recipes[recipe];
        match reflected_value_membership_with_viewer(vm, value, target, Some(&spec.viewer)) {
            ReflectedMembership::Member => return Ok(true),
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }

    if !spec.surfaces.is_empty() {
        let actual = reify::runtime_type_of_value(vm, value);
        let value_class = value.class(vm);
        let class_side_target = value.as_obj().and_then(|id| matches!(vm.heap.get(id), Object::Class(_)).then_some(id));
        for surface in spec.surfaces.iter() {
            match relation::value_satisfies_surface_row_spec(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                &vm.heap,
                &vm.dispatch_world,
                &vm.module_registry,
                &vm.universe.classes,
                &vm.interner,
                actual,
                value_class,
                class_side_target,
                surface,
                &resolved_recipes,
                Some(&spec.viewer),
            ) {
                Some(true) => return Ok(true),
                Some(false) => {}
                None => saw_unavailable = true,
            }
        }
    }

    for term in spec.terms.iter() {
        match value_matches_surface_term(vm, value, term, &resolved_recipes, &spec.viewer) {
            ReflectedMembership::Member => return Ok(true),
            ReflectedMembership::NotMember => {}
            ReflectedMembership::Unavailable => saw_unavailable = true,
        }
    }

    if saw_unavailable {
        Err(RuntimeError::Message(
            "type-test target requires unavailable runtime membership evidence".into(),
        ))
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::method::MethodObject;
    use crate::typing::LoadedSemanticMetadata;
    use crate::typing::handle::MetadataPoolId;
    use crate::vm::VM;
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath};
    use telos_native_meta::UniverseKey;
    use telos_semantic::core_surface::universe_declaration;
    use telos_semantic::metadata::stable_identity::{to_field_key_ref, to_stable_declaration};
    use telos_semantic::scalar::StaticInt;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::declaration::{
        CallableParameterRecord, CallableSemanticRecord, DeclarationTypeFlags, DeclarationTypeRecord, PublishedTypeAuthority, PublishedTypeSlot, RestModeRef,
        StaticCallContractRef,
    };
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::header::*;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide};
    use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
    use telos_type_meta::static_value::{StaticValueNode, StaticValueNodeEntry, StaticValueNodeId};
    use telos_type_meta::type_node::{
        AnonymousRecordRemainderRef, AnonymousRecordTypeRef, AnonymousTupleRemainderRef, CallableParamRef, CallableTypeRef, OpenTupleTypeRef, PackTypeRef,
        RecordFieldRef, StructuralMemberPresenceRef, TupleElementRef, TypeNode, TypeNodeEntry, TypeNodeId,
    };

    fn test_header() -> SemanticMetadataHeader {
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

    struct MetaBuilder {
        kinds: Vec<KindNodeEntry>,
        types: Vec<TypeNodeEntry>,
        values: Vec<StaticValueNodeEntry>,
        parameters: Vec<telos_type_meta::generic::TypeParameterRecord>,
        generic_signatures: Vec<telos_type_meta::generic::GenericSignatureRecord>,
        declarations: Vec<DeclarationTypeRecord>,
        callables: Vec<CallableSemanticRecord>,
    }

    impl MetaBuilder {
        fn new() -> Self {
            Self {
                kinds: vec![KindNodeEntry {
                    node: KindNode::Type,
                    structural_fingerprint: Fingerprint128::ZERO,
                }],
                types: Vec::new(),
                values: Vec::new(),
                parameters: Vec::new(),
                generic_signatures: Vec::new(),
                declarations: Vec::new(),
                callables: Vec::new(),
            }
        }

        fn add_type(&mut self, form: TypeNode) -> TypeNodeId {
            let id = TypeNodeId(self.types.len() as u32);
            self.types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn add_invariant_signature(&mut self, declaration: &StableDeclarationRef, names: &[&str]) -> telos_type_meta::generic::GenericSignatureRecordId {
            use telos_type_meta::generic::{
                GenericParameterModeRef, GenericSignatureRecord, GenericSignatureRecordId, StableTypeParameterOwnerRef, StableTypeParameterRef,
                TypeParameterRecord, VarianceRef,
            };
            let owner = StableTypeParameterOwnerRef::Declaration(declaration.clone());
            let parameters = names
                .iter()
                .enumerate()
                .map(|(index, name)| {
                    let id = StableTypeParameterRef {
                        owner: owner.clone(),
                        index: index as u32,
                    };
                    self.parameters.push(TypeParameterRecord {
                        id: id.clone(),
                        name: (*name).into(),
                        kind: KindNodeId(0),
                        variance: VarianceRef::Invariant,
                        mode: GenericParameterModeRef::Single,
                        source: None,
                    });
                    id
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let id = GenericSignatureRecordId(self.generic_signatures.len() as u32);
            self.generic_signatures.push(GenericSignatureRecord {
                owner,
                parameters,
                constraints: Box::new([]),
            });
            id
        }

        fn add_val(&mut self, node: StaticValueNode) -> StaticValueNodeId {
            let id = StaticValueNodeId(self.values.len() as u32);
            self.values.push(StaticValueNodeEntry {
                node,
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        }

        fn register_into(&self, vm: &mut VM) -> MetadataPoolId {
            let pool_id = MetadataPoolId(vm.typing_registry.pool_count() as u32);
            let bundle = SemanticMetadataBundle {
                header: test_header(),
                kinds: self.kinds.clone().into_boxed_slice(),
                types: self.types.clone().into_boxed_slice(),
                scoped_types: Box::new([]),
                parameters: self.parameters.clone().into_boxed_slice(),
                generic_signatures: self.generic_signatures.clone().into_boxed_slice(),
                declarations: self.declarations.clone().into_boxed_slice(),
                static_domains: Box::new([]),
                static_values: self.values.clone().into_boxed_slice(),
                static_constants: Box::new([]),
                static_definitions: Box::new([]),
                aliases: Box::new([]),
                callables: self.callables.clone().into_boxed_slice(),
                fields: Box::new([]),
                module_roots: Box::new([]),
                runtime_roots: Box::new([]),
                occurrences: Box::new([]),
                extensions: Box::new([]),
            };
            vm.typing_registry.register_pool(LoadedSemanticMetadata::new(pool_id, Arc::new(bundle)))
        }
    }

    fn make_tuple(vm: &mut VM, elements: Vec<(Option<&str>, Value)>) -> Value {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (label, value) in elements {
            match label {
                None => positionals.push(value),
                Some(name) => labeled.push((vm.interner.intern(name), value)),
            }
        }
        crate::product::finish_tuple(vm, positionals, labeled).expect("tuple")
    }

    fn make_pack(vm: &mut VM, elements: Vec<(Option<&str>, Value)>) -> Value {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for (label, value) in elements {
            match label {
                None => positionals.push(value),
                Some(name) => labeled.push((vm.interner.intern(name), value)),
            }
        }
        crate::product::finish_pack(vm, positionals, labeled).expect("pack")
    }

    fn make_record(vm: &mut VM, entries: Vec<(FieldKey, Value)>) -> Value {
        crate::product::finish_record(vm, entries).expect("record")
    }

    fn runtime_descriptor(vm: &mut VM, ty: RuntimeTypeRef) -> Value {
        let descriptor_class = vm.universe.typing_classes.get("TypeDescriptor").expect("TypeDescriptor");
        reify::reify_runtime_type_form(&mut vm.runtime_typing_context, ty, &vm.typing_registry, &mut vm.heap, descriptor_class).expect("runtime descriptor")
    }

    #[test]
    fn runtime_type_relation_compares_denotations_and_rejects_non_types() {
        use crate::bytecode::RuntimeTypeOperation::{Equivalent, Subtype};
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let never_t = b.add_type(TypeNode::Never);
        let unit_t = b.add_type(TypeNode::Unit);
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let any = runtime_descriptor(&mut vm, base(any_t));
        let never = runtime_descriptor(&mut vm, base(never_t));
        let unit = runtime_descriptor(&mut vm, base(unit_t));
        let unit_again = runtime_descriptor(&mut vm, base(unit_t));
        for (left, right, operation, expected) in [
            (never, unit, Subtype, true),
            (unit, any, Subtype, true),
            (any, unit, Subtype, false),
            (unit, unit_again, Equivalent, true),
            (unit, any, Equivalent, false),
        ] {
            assert_eq!(runtime_type_relation(&mut vm, left, right, operation).unwrap(), Value::bool(expected));
        }
        assert!(runtime_type_relation(&mut vm, unit, Value::int(42), Subtype).is_err());
    }

    #[test]
    fn runtime_type_form_equality_and_hash_share_semantic_union_identity() {
        use crate::bytecode::RuntimeTypeOperation::Equal;

        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let unit_t = b.add_type(TypeNode::Unit);
        let absorbed_t = b.add_type(TypeNode::Union(Box::new([unit_t, any_t])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let any = runtime_descriptor(&mut vm, base(any_t));
        let absorbed = runtime_descriptor(&mut vm, base(absorbed_t));

        assert_eq!(
            runtime_type_relation(&mut vm, absorbed, any, Equal).unwrap(),
            Value::bool(true),
            "general TypeForm equality must observe proper-type union absorption"
        );
        assert_eq!(
            runtime_type_hash(&mut vm, absorbed).unwrap(),
            runtime_type_hash(&mut vm, any).unwrap(),
            "semantically equal TypeForm values must have equal runtime hashes"
        );
        assert!(runtime_type_hash(&mut vm, Value::int(42)).is_err());
    }

    #[test]
    fn runtime_type_union_normalizes_and_rejects_non_type_operands() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let never_t = b.add_type(TypeNode::Never);
        let unit_t = b.add_type(TypeNode::Unit);
        let exact_t = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let union_t = b.add_type(TypeNode::Union(Box::new([unit_t, exact_t])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let unit = runtime_descriptor(&mut vm, base(unit_t));
        let exact = runtime_descriptor(&mut vm, base(exact_t));
        let never = runtime_descriptor(&mut vm, base(never_t));
        let any = runtime_descriptor(&mut vm, base(any_t));
        let expected = runtime_descriptor(&mut vm, base(union_t));
        let combined = runtime_type_union(&mut vm, unit, exact).expect("type union");
        let duplicate = runtime_type_union(&mut vm, combined, unit).expect("flatten and deduplicate");
        let absorbed = runtime_type_union(&mut vm, combined, any).expect("Any absorption");
        let bottom = runtime_type_union(&mut vm, unit, never).expect("Never elimination");
        for (left, right) in [(combined, expected), (duplicate, expected), (absorbed, any), (bottom, unit)] {
            let left = reified_value_denotation(&mut vm, left).unwrap().ty;
            let right = reified_value_denotation(&mut vm, right).unwrap().ty;
            assert!(inspect::equivalent(&vm.runtime_typing_context, &vm.typing_registry, left, right));
        }
        assert!(vm.heap.runtime_test_evidence(combined.as_obj().unwrap()).is_none());
        let witness = admit_runtime_test_value(&mut vm, combined, base(any_t)).unwrap().unwrap();
        assert!(witness.admits(&mut vm, Value::int(42)).unwrap());
        assert!(!witness.admits(&mut vm, Value::int(43)).unwrap());
        assert!(runtime_type_union(&mut vm, unit, Value::int(42)).is_err());
    }

    #[test]
    fn runtime_type_intersection_normalizes_and_rejects_non_type_operands() {
        use crate::bytecode::RuntimeTypeOperation::Equal;

        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let never_t = b.add_type(TypeNode::Never);
        let unit_t = b.add_type(TypeNode::Unit);
        let exact_t = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let intersection_t = b.add_type(TypeNode::Intersection(Box::new([unit_t, exact_t])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let unit = runtime_descriptor(&mut vm, base(unit_t));
        let exact = runtime_descriptor(&mut vm, base(exact_t));
        let never = runtime_descriptor(&mut vm, base(never_t));
        let any = runtime_descriptor(&mut vm, base(any_t));
        let expected = runtime_descriptor(&mut vm, base(intersection_t));

        let combined = runtime_type_intersection(&mut vm, unit, exact).expect("type intersection");
        let duplicate = runtime_type_intersection(&mut vm, combined, exact).expect("flatten and deduplicate");
        let top_identity = runtime_type_intersection(&mut vm, combined, any).expect("Any identity");
        let bottom = runtime_type_intersection(&mut vm, unit, never).expect("Never absorption");

        for (left, right) in [(combined, expected), (duplicate, expected), (top_identity, expected), (bottom, never)] {
            assert_eq!(runtime_type_relation(&mut vm, left, right, Equal).unwrap(), Value::bool(true));
        }
        let combined_ty = reified_value_denotation(&mut vm, combined).unwrap().ty;
        assert_eq!(reflected_value_membership(&mut vm, Value::unit(), combined_ty), ReflectedMembership::NotMember);
        assert_eq!(reflected_value_membership(&mut vm, Value::int(42), combined_ty), ReflectedMembership::NotMember);
        assert!(runtime_type_intersection(&mut vm, unit, Value::int(42)).is_err());
    }

    #[test]
    fn runtime_test_admission_preserves_actual_denotation_and_bound() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let never_t = b.add_type(TypeNode::Never);
        let unit_t = b.add_type(TypeNode::Unit);
        let exact_t = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let union_t = b.add_type(TypeNode::Union(Box::new([unit_t, exact_t])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let target = runtime_descriptor(&mut vm, base(union_t));
        let witness = admit_runtime_test_value(&mut vm, target, base(any_t))
            .expect("valid bound")
            .expect("total union");
        assert_eq!(witness.target(), base(union_t));
        assert_eq!(witness.bound(), base(any_t));
        for (value, expected) in [
            (Value::unit(), true),
            (Value::int(42), true),
            (Value::int(43), false),
            (Value::bool(false), false),
        ] {
            assert_eq!(witness.admits(&mut vm, value).unwrap(), expected);
            assert_eq!(
                reflected_value_membership(&mut vm, value, witness.target()),
                ReflectedMembership::from_bool(expected)
            );
        }
        assert!(matches!(
            admit_runtime_test_value(&mut vm, target, base(never_t)),
            Err(RuntimeError::Internal(_))
        ));
    }

    #[test]
    fn runtime_test_admission_for_base_intersection_is_conjunctive_and_total() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let unit_t = b.add_type(TypeNode::Unit);
        let exact_42 = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let exact_43 = b.add_type(TypeNode::ConstInt(StaticInt::from(43)));
        let left = b.add_type(TypeNode::Union(Box::new([unit_t, exact_42])));
        let right = b.add_type(TypeNode::Union(Box::new([exact_42, exact_43])));
        let intersection = b.add_type(TypeNode::Intersection(Box::new([left, right])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };

        let target = runtime_descriptor(&mut vm, base(intersection));
        let witness = admit_runtime_test_value(&mut vm, target, base(any_t))
            .expect("valid intersection admission")
            .expect("all base intersection constituents are total");
        assert_eq!(witness.target(), base(intersection));
        assert_eq!(witness.bound(), base(any_t));

        for (value, expected) in [(Value::unit(), false), (Value::int(42), true), (Value::int(43), false), (Value::int(44), false)] {
            assert_eq!(witness.admits(&mut vm, value).unwrap(), expected);
            assert_eq!(
                reflected_value_membership(&mut vm, value, base(intersection)),
                ReflectedMembership::from_bool(expected)
            );
        }
    }

    #[test]
    fn runtime_test_admission_refuses_incomplete_evidence_and_invalid_handles() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let kind = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let mixed = b.add_type(TypeNode::Union(Box::new([any, kind])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let unsupported = runtime_descriptor(&mut vm, base(mixed));
        assert!(
            admit_runtime_test_value(&mut vm, unsupported, base(any)).unwrap().is_none(),
            "a subject-specific positive union result cannot certify every alternative"
        );
        let missing = runtime_descriptor(&mut vm, base(TypeNodeId(u32::MAX)));
        assert!(matches!(admit_runtime_test_value(&mut vm, missing, base(any)), Err(RuntimeError::Internal(_))));
        assert!(matches!(
            admit_runtime_test_value(&mut vm, Value::int(1), base(any)),
            Err(RuntimeError::Internal(_))
        ));
        let erased = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Dynamic".into()));
        let erased_value = runtime_descriptor(&mut vm, erased);
        assert!(admit_runtime_test_value(&mut vm, erased_value, base(any)).unwrap().is_none());
    }

    #[test]
    fn runtime_test_admission_accepts_canonical_nongeneric_class_objects() {
        let mut vm = VM::new_kernel();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let int_class = vm.universe.classes.int_class;
        vm.typing_registry.register_nominal_binding(int_decl.clone(), int_class);
        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let any_t = b.add_type(TypeNode::Any);
        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl,
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int_t,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let pool = b.register_into(&mut vm);
        let bound = RuntimeTypeRef::Base { pool, node: any_t };
        let witness = admit_runtime_test_value(&mut vm, Value::obj(int_class), bound)
            .expect("valid nominal bound")
            .expect("proper class object");
        assert!(witness.admits(&mut vm, Value::int(1)).unwrap());
        assert!(!witness.admits(&mut vm, Value::unit()).unwrap());
        assert_eq!(witness.bound(), bound);
    }

    #[test]
    fn context_local_descriptor_membership_uses_its_actual_owner() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let unit = b.add_type(TypeNode::Unit);
        let any = b.add_type(TypeNode::Any);
        let exact_value = b.add_val(StaticValueNode::Type(unit));
        let exact_unit = b.add_type(TypeNode::Exact(exact_value));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let runtime_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Never".into()));
        let RuntimeTypeRef::Overlay(runtime_id) = runtime_ty else { unreachable!() };
        let mut local = crate::typing::TypingContextData::new(Box::new([pool]));
        for index in 0..runtime_id.0 {
            local.overlay.type_ref(RuntimeOverlayTypeNode::Special(format!("filler-{index}").into()));
        }
        let local_ty = local.overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into()));
        assert_eq!(local_ty, runtime_ty, "distinct contexts deliberately share a raw overlay index");
        let context_class = vm.universe.typing_classes.get("TypingContext").expect("TypingContext");
        let descriptor_class = vm.universe.typing_classes.get("TypeDescriptor").expect("TypeDescriptor");
        let context = vm.heap.alloc(Object::Typing(Box::new(crate::heap::TypingObject {
            class: context_class,
            payload: TypingPayload::Context(local),
        })));
        let descriptor = reify::reify_type_form(context, local_ty, &vm.typing_registry, &mut vm.heap, descriptor_class).unwrap();
        let runtime_value = runtime_descriptor(&mut vm, runtime_ty);
        assert_eq!(reflected_value_membership(&mut vm, descriptor, base(exact_unit)), ReflectedMembership::Member);
        assert_eq!(
            reflected_value_membership(&mut vm, runtime_value, base(exact_unit)),
            ReflectedMembership::NotMember
        );
        assert!(matches!(admit_runtime_test_value(&mut vm, descriptor, base(any)),
            Err(RuntimeError::Message(message)) if message.contains("VALIDATE_RUNTIME_VALUES")));
        let TypingPayload::Context(data) = &mut vm.heap.as_typing_object_mut(context).unwrap().payload else {
            unreachable!()
        };
        data.capabilities = data.capabilities.with(crate::typing::TypingCapability::ValidateRuntimeValues);
        assert!(
            admit_runtime_test_value(&mut vm, descriptor, base(any)).unwrap().is_none(),
            "a foreign overlay cannot be silently treated as a runtime-owned target"
        );
        let base_descriptor = reify::reify_type_form(context, base(unit), &vm.typing_registry, &mut vm.heap, descriptor_class).unwrap();
        let witness = admit_runtime_test_value(&mut vm, base_descriptor, base(any)).unwrap().unwrap();
        assert!(witness.admits(&mut vm, Value::unit()).unwrap());
    }

    fn add_refined_carrier(b: &mut MetaBuilder, bound: TypeNodeId, declaration: StableDeclarationRef) -> TypeNodeId {
        let origin = b.add_type(TypeNode::Nominal { declaration });
        let kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        b.types[origin.0 as usize].kind = kind;
        b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([telos_type_meta::type_node::StaticArgumentRef::Term(bound)]),
        })
    }

    #[test]
    fn runtime_test_operations_preserve_identity_bounds_and_exact_option_specialization() {
        let mut vm = VM::new_kernel();
        let builtins = telos_semantic::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let test_decl = to_stable_declaration(&builtins.test_of);
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let unit = b.add_type(TypeNode::Unit);
        let unsupported = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let test_any = add_refined_carrier(&mut b, any, test_decl.clone());
        let test_unit = add_refined_carrier(&mut b, unit, test_decl.clone());
        let never = b.add_type(TypeNode::Never);
        let test_never = add_refined_carrier(&mut b, never, test_decl);
        let forged = add_refined_carrier(
            &mut b,
            any,
            to_stable_declaration(&telos_modules::DeclarationId::new(ModuleId::universe_root(), "TestOf".into())),
        );
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let carrier = runtime_descriptor(&mut vm, base(unit));
        let root_depth = vm.temp_root_depth();
        vm.push_temp_root(carrier);
        let protected_depth = vm.temp_root_depth();
        assert!(build_exact_option(&mut vm, base(any), Some(Value::nil())).is_err());
        assert_eq!(vm.temp_root_depth(), protected_depth);
        vm.truncate_temp_roots(root_depth);
        assert!(runtime_test_admits(&mut vm, carrier, base(any), Value::unit()).is_err());
        assert_eq!(reflected_value_membership(&mut vm, carrier, base(test_any)), ReflectedMembership::Unavailable);
        assert_eq!(reflected_value_membership(&mut vm, carrier, base(test_never)), ReflectedMembership::NotMember);
        assert_eq!(
            reflected_value_membership(&mut vm, Value::int(42), base(test_any)),
            ReflectedMembership::NotMember
        );
        assert!(runtime_test_as_test(&mut vm, carrier, base(any), base(forged)).is_err());
        assert!(runtime_test_as_test(&mut vm, carrier, base(any), base(test_unit)).is_err());
        assert!(vm.heap.runtime_test_evidence(carrier.as_obj().unwrap()).is_none());

        let admitted = runtime_test_as_test(&mut vm, carrier, base(any), base(test_any)).unwrap();
        assert!(vm.unwrap_some_value(admitted).unwrap().same_as(&carrier));
        assert!(vm.heap.runtime_test_evidence(carrier.as_obj().unwrap()).is_some());
        assert_eq!(reflected_value_membership(&mut vm, carrier, base(test_any)), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, carrier, base(test_unit)), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, carrier, base(test_never)), ReflectedMembership::NotMember);
        assert!(runtime_test_admits(&mut vm, carrier, base(any), Value::unit()).unwrap());
        assert!(!runtime_test_admits(&mut vm, carrier, base(any), Value::int(42)).unwrap());
        assert!(runtime_test_admits(&mut vm, carrier, base(unit), Value::unit()).unwrap());
        let yes = runtime_test_narrow(&mut vm, carrier, base(any), Value::unit()).unwrap();
        let no = runtime_test_narrow(&mut vm, carrier, base(any), Value::int(42)).unwrap();
        assert!(vm.unwrap_some_value(yes).unwrap().is_unit());
        assert!(no.is_none());
        assert_eq!(vm.runtime_sum_specialization_of(yes), vm.runtime_sum_specialization_of(no));
        assert!(vm.runtime_sum_specialization_of(yes).is_some());

        let unsupported = runtime_descriptor(&mut vm, base(unsupported));
        let refused = runtime_test_as_test(&mut vm, unsupported, base(any), base(test_any)).unwrap();
        assert!(refused.is_none());
        assert_eq!(vm.runtime_sum_specialization_of(admitted), vm.runtime_sum_specialization_of(refused));
        assert!(vm.heap.runtime_test_evidence(unsupported.as_obj().unwrap()).is_none());

        // The successful asTest result must retain its exact TestOf<Any> payload
        // classifier, and narrow must preserve an already specialized Some.
        let spec = vm.adt_registry.specialization(vm.runtime_sum_specialization_of(admitted).unwrap()).unwrap();
        let args = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, spec.exact_type).unwrap();
        assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, args[0], base(test_any)).unwrap());
        let top = runtime_descriptor(&mut vm, base(any));
        runtime_test_as_test(&mut vm, top, base(any), base(test_any)).unwrap();
        let nested = runtime_test_narrow(&mut vm, top, base(any), yes).unwrap();
        let inner = vm.unwrap_some_value(nested).unwrap();
        assert!(inner.same_as(&yes));
        assert_eq!(vm.runtime_sum_specialization_of(inner), vm.runtime_sum_specialization_of(yes));
    }

    #[test]
    fn tuple_native_lookup_constructs_exact_option() {
        use crate::primitive::tuple::tuple_at_with_payload;
        use crate::product::finish_tuple_value;

        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let unit = b.add_type(TypeNode::Unit);
        let any = b.add_type(TypeNode::Any);
        let never = b.add_type(TypeNode::Never);
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let tuple = finish_tuple_value(&mut vm, vec![Value::unit()], vec![]).unwrap();
        let yes = tuple_at_with_payload(&mut vm, tuple, Value::int(0), base(unit)).unwrap();
        let no = tuple_at_with_payload(&mut vm, tuple, Value::int(1), base(unit)).unwrap();
        assert!(vm.unwrap_some_value(yes).unwrap().is_unit());
        assert!(no.is_none());
        let specialization = vm.runtime_sum_specialization_of(yes).unwrap();
        assert_eq!(vm.runtime_sum_specialization_of(no), Some(specialization));
        let spec = vm.adt_registry.specialization(specialization).unwrap();
        let option_unit = spec.exact_type;
        let args = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, option_unit).unwrap();
        assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, args[0], base(unit)).unwrap());

        let broad = tuple_at_with_payload(&mut vm, tuple, Value::int(0), base(any)).unwrap();
        assert_ne!(vm.runtime_sum_specialization_of(broad), Some(specialization));
        let absent = tuple_at_with_payload(&mut vm, tuple, Value::int(9), base(never)).unwrap();
        assert!(absent.is_none());
        let absent_spec = vm.adt_registry.specialization(vm.runtime_sum_specialization_of(absent).unwrap()).unwrap();
        let args = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, absent_spec.exact_type).unwrap();
        assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, args[0], base(never)).unwrap());

        use crate::primitive::tuple::tuple_at_with_result_recipe;
        let env = RuntimeTypeEnvironment::new(Vec::new());
        let closed = RuntimeTypeRecipe::Closed;
        let roots = vm.temp_root_depth();
        let checked = tuple_at_with_result_recipe(&mut vm, tuple, Value::int(0), closed(base(unit)), closed(option_unit), &env).unwrap();
        assert_eq!(vm.runtime_sum_specialization_of(checked), Some(specialization));
        let checked_miss = tuple_at_with_result_recipe(&mut vm, tuple, Value::int(9), closed(base(unit)), closed(option_unit), &env).unwrap();
        assert_eq!(vm.runtime_sum_specialization_of(checked_miss), Some(specialization));
        assert!(tuple_at_with_result_recipe(&mut vm, tuple, Value::int(9), closed(base(any)), closed(option_unit), &env).is_err());
        assert!(tuple_at_with_result_recipe(&mut vm, tuple, Value::int(9), closed(base(unit)), closed(base(unit)), &env).is_err());
        let option_never = vm
            .adt_registry
            .specialization(vm.runtime_sum_specialization_of(absent).unwrap())
            .unwrap()
            .exact_type;
        assert!(tuple_at_with_result_recipe(&mut vm, tuple, Value::int(0), closed(base(never)), closed(option_never), &env).is_err());
        assert_eq!(vm.temp_root_depth(), roots);

        let nested_tuple = finish_tuple_value(&mut vm, vec![no], vec![]).unwrap();
        let nested = tuple_at_with_payload(&mut vm, nested_tuple, Value::int(0), option_unit).unwrap();
        let inner = vm.unwrap_some_value(nested).unwrap();
        assert!(inner.is_none());
        assert_eq!(vm.runtime_sum_specialization_of(inner), Some(specialization));
    }

    #[test]
    fn tuple_native_lookup_instantiates_checked_template() {
        use crate::primitive::tuple::tuple_at_with_result_recipe;
        use telos_type_meta::identity::StableTypeMemberRef;
        use telos_type_meta::type_node::{TypeMemberArgumentRef, TypeMemberProjectionRef, TypeMemberSelectorRef};

        let mut vm = VM::new_kernel();
        let owner = telos_semantic::core_surface::CoreDeclarationIds::default().option;
        vm.ensure_canonical_universe_enum_registered(&owner).unwrap();
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let unit = b.add_type(TypeNode::Unit);
        let semantic_receiver = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: any,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let tuple_decl = to_stable_declaration(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple));
        let generic_owner = to_stable_declaration(&telos_modules::DeclarationId::new(ModuleId::universe_root(), "TupleRecipeProbe".into()));
        b.add_invariant_signature(&generic_owner, &["Receiver"]);
        let parameter = b.parameters.last().unwrap().id.clone();
        let subject = b.add_type(TypeNode::Parameter(parameter.clone()));
        let projection = |key: i64| {
            TypeNode::TypeMemberProjection(TypeMemberProjectionRef {
                subject,
                selector: TypeMemberSelectorRef::Named("At".into()),
                arguments: Box::new([TypeMemberArgumentRef::ConstInt(key.into())]),
                source_declaration: Some(StableTypeMemberRef {
                    owner: tuple_decl.clone(),
                    selector: "At".into(),
                }),
            })
        };
        let first = b.add_type(projection(0));
        let last = b.add_type(projection(-1));
        let first_result = add_refined_carrier(&mut b, first, to_stable_declaration(&owner));
        let last_result = add_refined_carrier(&mut b, last, to_stable_declaration(&owner));
        let wrong_owner = to_stable_declaration(&telos_modules::DeclarationId::new(ModuleId::universe_root(), "Option".into()));
        assert_ne!(wrong_owner, to_stable_declaration(&owner));
        let wrong_origin_result = add_refined_carrier(&mut b, first, wrong_owner);
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let template = |node| RuntimeTypeRecipe::Template(base(node));
        let env = RuntimeTypeEnvironment::new(vec![(parameter, base(semantic_receiver))]);
        // The physical first component is narrower than the semantic receiver
        // bound. The result classifier must retain Any, not infer Int.
        let physical = make_tuple(&mut vm, vec![(None, Value::int(7)), (None, Value::unit())]);
        for (key, payload_recipe, result_recipe, expected) in [(0, first, first_result, any), (-1, last, last_result, unit)] {
            let result = tuple_at_with_result_recipe(&mut vm, physical, Value::int(key), template(payload_recipe), template(result_recipe), &env).unwrap();
            let spec = vm.adt_registry.specialization(vm.runtime_sum_specialization_of(result).unwrap()).unwrap();
            let arguments = inspect::arguments(&vm.runtime_typing_context, &vm.typing_registry, spec.exact_type).unwrap();
            assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, arguments[0], base(expected)).unwrap());
        }
        let unbound = RuntimeTypeEnvironment::new(Vec::new());
        assert!(tuple_at_with_result_recipe(&mut vm, physical, Value::int(0), template(first), template(first_result), &unbound).is_err());
        assert!(tuple_at_with_result_recipe(&mut vm, physical, Value::int(0), template(first), template(last_result), &env).is_err());
        assert!(tuple_at_with_result_recipe(&mut vm, physical, Value::int(0), template(first), template(wrong_origin_result), &env).is_err());
    }

    #[test]
    fn tuple_checked_native_result_rejects_inconsistent_operands_and_recipes() {
        use crate::primitive::tuple::{TupleAtCheckedResultRecipes, tuple_at_with_checked_result};
        use crate::typing::environment::RuntimeStaticValueRef;

        let mut vm = VM::new_kernel();
        let owner = telos_semantic::core_surface::CoreDeclarationIds::default().option;
        vm.ensure_canonical_universe_enum_registered(&owner).unwrap();
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let unit = b.add_type(TypeNode::Unit);
        let never = b.add_type(TypeNode::Never);
        let receiver = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: any,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let single = b.add_type(TypeNode::Tuple(Box::new([TupleElementRef {
            label: None,
            ty: any,
            presence: StructuralMemberPresenceRef::Required,
        }])));
        let union = b.add_type(TypeNode::Union(Box::new([unit, single])));
        let key0 = b.add_type(TypeNode::ConstInt(0i64.into()));
        let key_last = b.add_type(TypeNode::ConstInt((-1i64).into()));
        let key9 = b.add_type(TypeNode::ConstInt(9i64.into()));
        let huge_integer: num_bigint::BigInt = "922337203685477580800".parse().unwrap();
        let huge = b.add_val(StaticValueNode::Int(huge_integer.clone().into()));
        let huge_key = b.add_type(TypeNode::Exact(huge));
        let parameter_owner = to_stable_declaration(&telos_modules::DeclarationId::new(ModuleId::universe_root(), "TupleCheckedKeyProbe".into()));
        b.add_invariant_signature(&parameter_owner, &["Receiver", "I"]);
        let receiver_parameter = b.parameters[b.parameters.len() - 2].id.clone();
        let parameter = b.parameters.last().unwrap().id.clone();
        let dependent_receiver = b.add_type(TypeNode::Parameter(receiver_parameter.clone()));
        let dependent_key = b.add_type(TypeNode::Parameter(parameter.clone()));
        let tuple_owner = to_stable_declaration(&universe_declaration(UniverseKey::Tuple));
        let dependent_payload = b.add_type(TypeNode::TypeMemberProjection(telos_type_meta::type_node::TypeMemberProjectionRef {
            subject: dependent_receiver,
            selector: telos_type_meta::type_node::TypeMemberSelectorRef::Subscript,
            arguments: Box::new([telos_type_meta::type_node::TypeMemberArgumentRef::Type(dependent_key)]),
            source_declaration: Some(telos_type_meta::identity::StableTypeMemberRef {
                owner: tuple_owner,
                selector: "[]".into(),
            }),
        }));
        let dependent_value = b.add_val(StaticValueNode::Int((-1i64).into()));
        let option_any = add_refined_carrier(&mut b, any, to_stable_declaration(&owner));
        let option_unit = add_refined_carrier(&mut b, unit, to_stable_declaration(&owner));
        let option_never = add_refined_carrier(&mut b, never, to_stable_declaration(&owner));
        let dependent_result = add_refined_carrier(&mut b, dependent_payload, to_stable_declaration(&owner));
        // The second coordinate of (Any, *: Unit) is conditional; both
        // a hit and a miss must have the same Option<Unit> specialization.
        let open = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: any,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(unit),
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let key1 = b.add_type(TypeNode::ConstInt(1i64.into()));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let recipe = |node| RuntimeTypeRecipe::Closed(base(node));
        let env = RuntimeTypeEnvironment::new_with_values(
            vec![(receiver_parameter, base(receiver))],
            vec![(parameter, RuntimeStaticValueRef { pool, node: dependent_value })],
        )
        .unwrap();
        let empty_env = RuntimeTypeEnvironment::new(Vec::new());
        let spec = |receiver, key, payload, result| TupleAtCheckedResultRecipes {
            receiver: recipe(receiver),
            key: crate::primitive::tuple::TupleCheckedKeyRecipe::Integer(base(key)),
            payload: recipe(payload),
            result: recipe(result),
        };
        let physical = make_tuple(&mut vm, vec![(None, Value::int(7)), (None, Value::unit())]);
        let one = make_tuple(&mut vm, vec![(None, Value::int(7))]);
        let huge_value = crate::value::normalize_bigint(huge_integer, &mut vm.heap);
        let root_depth = vm.temp_root_depth();
        // Keep host-held inputs alive across all test calls, including any
        // allocation performed by membership and Option construction.
        for value in [physical, one, huge_value] {
            vm.push_temp_root(value);
        }
        let depth = vm.temp_root_depth();

        for (value, key, expected, contract) in [
            (physical, Value::int(0), Some(Value::int(7)), spec(receiver, key0, any, option_any)),
            (physical, Value::int(-1), Some(Value::unit()), spec(receiver, dependent_key, unit, option_unit)),
            (physical, huge_value, None, spec(receiver, huge_key, never, option_never)),
            (physical, Value::int(9), None, spec(receiver, key9, never, option_never)),
            (one, Value::int(0), Some(Value::int(7)), spec(union, key0, any, option_any)),
            (Value::unit(), Value::int(0), None, spec(union, key0, any, option_any)),
            (physical, Value::int(1), Some(Value::unit()), spec(open, key1, unit, option_unit)),
            (one, Value::int(1), None, spec(open, key1, unit, option_unit)),
        ] {
            let result = tuple_at_with_checked_result(&mut vm, value, key, &contract, &env).unwrap();
            assert_eq!(vm.unwrap_some_value(result), expected);
            let exact = vm
                .adt_registry
                .specialization(vm.runtime_sum_specialization_of(result).unwrap())
                .unwrap()
                .exact_type;
            let RuntimeTypeRecipe::Closed(expected_type) = contract.result else {
                unreachable!()
            };
            assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, exact, expected_type).unwrap());
            assert_eq!(vm.temp_root_depth(), depth);
        }
        let dependent_contract = TupleAtCheckedResultRecipes {
            receiver: RuntimeTypeRecipe::Template(base(dependent_receiver)),
            key: crate::primitive::tuple::TupleCheckedKeyRecipe::Integer(base(dependent_key)),
            payload: RuntimeTypeRecipe::Template(base(dependent_payload)),
            result: RuntimeTypeRecipe::Template(base(dependent_result)),
        };
        let dependent = tuple_at_with_checked_result(&mut vm, physical, Value::int(-1), &dependent_contract, &env).unwrap();
        assert_eq!(vm.unwrap_some_value(dependent), Some(Value::unit()));
        let exact = vm
            .adt_registry
            .specialization(vm.runtime_sum_specialization_of(dependent).unwrap())
            .unwrap()
            .exact_type;
        assert!(relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, exact, base(option_unit)).unwrap());
        assert_eq!(vm.temp_root_depth(), depth);

        // Each of these would be dangerous if only the payload/result pair
        // and the physical Some payload were checked. In particular two
        // different out-of-range keys both physically miss.
        for (value, key, contract) in [
            (physical, Value::int(10), spec(receiver, key9, never, option_never)),
            (physical, Value::int(9), spec(receiver, key9, any, option_any)),
            (physical, Value::int(0), spec(receiver, key0, unit, option_unit)),
            (physical, Value::int(0), spec(receiver, key0, any, option_unit)),
            (one, Value::int(9), spec(receiver, key9, never, option_never)),
            (Value::unit(), Value::int(9), spec(never, key9, never, option_never)),
            (physical, Value::float(9.0), spec(receiver, key9, never, option_never)),
            (physical, Value::int(-1), spec(receiver, key_last, never, option_never)),
        ] {
            assert!(tuple_at_with_checked_result(&mut vm, value, key, &contract, &env).is_err(), "{contract:?}");
            assert_eq!(vm.temp_root_depth(), depth);
        }
        assert!(tuple_at_with_checked_result(&mut vm, physical, Value::int(-1), &spec(receiver, dependent_key, unit, option_unit), &empty_env).is_err());
        assert_eq!(vm.temp_root_depth(), depth);
        vm.truncate_temp_roots(root_depth);
    }

    #[test]
    fn runtime_refined_carrier_lattice_distinguishes_denotation_and_capability() {
        let mut vm = VM::new_kernel();
        let builtins = telos_semantic::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let never = b.add_type(TypeNode::Never);
        let unit = b.add_type(TypeNode::Unit);
        let type_form = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let subtype_any = add_refined_carrier(&mut b, any, to_stable_declaration(&builtins.subtype_of));
        let subtype_unit = add_refined_carrier(&mut b, unit, to_stable_declaration(&builtins.subtype_of));
        let subtype_never = add_refined_carrier(&mut b, never, to_stable_declaration(&builtins.subtype_of));
        let meta_any = add_refined_carrier(&mut b, any, to_stable_declaration(&builtins.meta));
        let test_any = add_refined_carrier(&mut b, any, to_stable_declaration(&builtins.test_of));
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let int_class = vm.universe.classes.int_class;
        vm.typing_registry.register_nominal_binding(int_decl.clone(), int_class);
        let int = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl,
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        // A constructor form with arrow kind is not a proper denotation.
        let constructor_kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let generic_class = vm.universe.classes.list_class;
        let generic_decl = to_stable_declaration(&universe_declaration(UniverseKey::List));
        vm.typing_registry.register_nominal_binding(generic_decl.clone(), generic_class);
        let constructor = b.add_type(TypeNode::Nominal {
            declaration: generic_decl.clone(),
        });
        b.types[constructor.0 as usize].kind = constructor_kind;
        b.declarations.push(DeclarationTypeRecord {
            declaration: generic_decl,
            flags: DeclarationTypeFlags::default(),
            kind: constructor_kind,
            form: constructor,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let arrow_form = b.add_type(TypeNode::TypeForm(constructor_kind));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let descriptor = runtime_descriptor(&mut vm, base(unit));
        assert_eq!(reflected_value_membership(&mut vm, descriptor, base(subtype_any)), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, descriptor, base(subtype_unit)), ReflectedMembership::Member);
        assert_eq!(
            reflected_value_membership(&mut vm, descriptor, base(subtype_never)),
            ReflectedMembership::NotMember
        );
        assert_eq!(reflected_value_membership(&mut vm, descriptor, base(meta_any)), ReflectedMembership::NotMember);
        assert_eq!(
            reflected_value_membership(&mut vm, descriptor, base(test_any)),
            ReflectedMembership::Unavailable
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(int_class), base(meta_any)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(int_class), base(test_any)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(int_class), base(subtype_any)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(generic_class), base(type_form)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(generic_class), base(arrow_form)),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::obj(generic_class), base(meta_any)),
            ReflectedMembership::Unavailable
        );
    }

    #[test]
    fn persistent_test_evidence_roots_nominals_and_expires_with_descriptor_generation() {
        let mut vm = VM::new_kernel();
        let class = crate::universe::core_classes::make_core_class(
            &mut vm.heap,
            "WitnessRoot",
            vm.universe.classes.object_class,
            vm.universe.classes.metaclass_class,
        );
        let declaration = to_stable_declaration(&telos_modules::DeclarationId::new(ModuleId::universe_root(), "WitnessRoot".into()));
        vm.typing_registry.register_nominal_binding(declaration.clone(), class);
        let mut b = MetaBuilder::new();
        let any = b.add_type(TypeNode::Any);
        let unit = b.add_type(TypeNode::Unit);
        let nominal = b.add_type(TypeNode::Nominal { declaration });
        let union = b.add_type(TypeNode::Union(Box::new([nominal, unit])));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let carrier = runtime_descriptor(&mut vm, base(union));
        let object = carrier.as_obj().unwrap();
        let witness = admit_runtime_test_value(&mut vm, carrier, base(any)).unwrap().unwrap();
        persist_test_witness(&mut vm, carrier, witness).unwrap();
        let mut roots = Vec::new();
        vm.collect_roots(&mut roots);
        roots.push(object);
        vm.heap.collect(&roots);
        assert!(vm.heap.try_get(class).is_some());
        assert!(vm.heap.runtime_test_evidence(object).is_some());
        roots.pop();
        vm.heap.collect(&roots);
        assert!(vm.heap.try_get(object).is_none());
        assert!(vm.heap.runtime_test_evidence(object).is_none());
        assert!(vm.heap.try_get(class).is_none());
        let replacement = runtime_descriptor(&mut vm, base(any)).as_obj().unwrap();
        assert_ne!(replacement, object);
        assert!(vm.heap.runtime_test_evidence(replacement).is_none());
    }

    #[test]
    fn phase3_reified_structural_and_exact_memberships_are_complete() {
        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        let bool_decl = to_stable_declaration(&universe_declaration(UniverseKey::Bool));

        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);
        vm.typing_registry.register_nominal_binding(str_decl.clone(), vm.universe.classes.string_class);
        vm.typing_registry.register_nominal_binding(bool_decl.clone(), vm.universe.classes.bool_class);

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl });
        let bool_t = b.add_type(TypeNode::Nominal { declaration: bool_decl });

        let closed_tuple_t = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: Some("tag".into()),
                ty: str_t,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let open_tuple_t = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(str_t),
            labeled_remainder: AnonymousTupleRemainderRef::Unconstrained,
        }));
        let pack_t = b.add_type(TypeNode::Pack(PackTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(bool_t),
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let rec_t = b.add_type(TypeNode::Record(Box::new([RecordFieldRef {
            key: to_field_key_ref(&FieldKey::symbol("x")),
            ty: int_t,
            presence: StructuralMemberPresenceRef::Required,
        }])));
        let anon_rec_t = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: to_field_key_ref(&FieldKey::symbol("x")),
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            remainder: AnonymousRecordRemainderRef::Typed(str_t),
        }));
        let exact_sym = b.add_val(StaticValueNode::Symbol("ok".into()));
        let exact_sym_t = b.add_type(TypeNode::Exact(exact_sym));
        let const_42_t = b.add_type(TypeNode::ConstInt(StaticInt::from(42)));
        let union_t = b.add_type(TypeNode::Union(Box::new([const_42_t, exact_sym_t])));
        let type_form_t = b.add_type(TypeNode::TypeForm(KindNodeId(0)));

        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl.clone(),
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int_t,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let pool = b.register_into(&mut vm);

        let hi = Value::obj(vm.heap.alloc_string("hi".into()));
        let tup_ok = make_tuple(&mut vm, vec![(None, Value::int(7)), (Some("tag"), hi)]);
        let tup_bad = make_tuple(&mut vm, vec![(None, Value::int(7)), (Some("tag"), Value::int(9))]);
        assert_eq!(
            reflected_value_membership(&mut vm, tup_ok, RuntimeTypeRef::Base { pool, node: closed_tuple_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, tup_bad, RuntimeTypeRef::Base { pool, node: closed_tuple_t }),
            ReflectedMembership::NotMember
        );

        let open_tup_ok = make_tuple(&mut vm, vec![(None, Value::int(1)), (None, hi), (Some("extra"), Value::bool(true))]);
        assert_eq!(
            reflected_value_membership(&mut vm, open_tup_ok, RuntimeTypeRef::Base { pool, node: open_tuple_t }),
            ReflectedMembership::Member
        );

        let pack_ok = make_pack(&mut vm, vec![(None, Value::int(5)), (None, Value::bool(false))]);
        let pack_bad = make_pack(&mut vm, vec![(None, Value::int(5)), (Some("k"), Value::bool(false))]);
        assert_eq!(
            reflected_value_membership(&mut vm, pack_ok, RuntimeTypeRef::Base { pool, node: pack_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, pack_bad, RuntimeTypeRef::Base { pool, node: pack_t }),
            ReflectedMembership::NotMember
        );

        let rec_one = make_record(&mut vm, vec![(FieldKey::symbol("x"), Value::int(3))]);
        let rec_two = make_record(&mut vm, vec![(FieldKey::symbol("x"), Value::int(3)), (FieldKey::symbol("y"), hi)]);
        assert_eq!(
            reflected_value_membership(&mut vm, rec_one, RuntimeTypeRef::Base { pool, node: rec_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, rec_two, RuntimeTypeRef::Base { pool, node: rec_t }),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership(&mut vm, rec_two, RuntimeTypeRef::Base { pool, node: anon_rec_t }),
            ReflectedMembership::Member
        );

        let ok_sym = Value::symbol(vm.interner.intern("ok"));
        let bad_sym = Value::symbol(vm.interner.intern("no"));
        assert_eq!(
            reflected_value_membership(&mut vm, Value::int(42), RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, ok_sym, RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, bad_sym, RuntimeTypeRef::Base { pool, node: union_t }),
            ReflectedMembership::NotMember
        );

        let int_cls_val = Value::obj(vm.universe.classes.int_class);
        assert_eq!(
            reflected_value_membership(&mut vm, int_cls_val, RuntimeTypeRef::Base { pool, node: type_form_t }),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, Value::int(1), RuntimeTypeRef::Base { pool, node: type_form_t }),
            ReflectedMembership::NotMember
        );
    }

    #[test]
    fn r11_exported_symbol_record_remainders_preserve_membership_and_cost() {
        use telos_semantic::metadata::export::MetadataExporter;
        use telos_semantic::types::TypeStore;
        use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowField, RecordRowTail};

        let mut vm = VM::new_kernel();
        let mut types = TypeStore::new();
        let symbol = universe_declaration(UniverseKey::Symbol);
        let int = universe_declaration(UniverseKey::Int);
        vm.typing_registry
            .register_nominal_binding(to_stable_declaration(&symbol), vm.universe.classes.symbol_class);
        vm.typing_registry
            .register_nominal_binding(to_stable_declaration(&int), vm.universe.classes.int_class);
        let symbol_ty = types.nominal_type(symbol);
        let int_ty = types.nominal_type(int);
        let target = types
            .record_row_type_checked(
                vec![RecordRowField::symbol_required("fixed", int_ty)],
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: symbol_ty,
                    value_type: int_ty,
                }),
            )
            .unwrap();
        let mut exporter = MetadataExporter::new(&types, None, None, None, MetadataProfile::RuntimePublic);
        let node = exporter.export_type_form(target).unwrap();
        let bundle = exporter.build_bundle(&[]).unwrap();
        let pool = vm.typing_registry.register_pool(LoadedSemanticMetadata::new(
            MetadataPoolId(vm.typing_registry.pool_count() as u32),
            Arc::new(bundle),
        ));
        let target = RuntimeTypeRef::Base { pool, node };
        let mut steps = 0;
        assert!(certify_total_target_with_steps(&vm, target, 0, &mut HashSet::new(), &mut steps).unwrap());
        assert_eq!(steps, 4, "record, fixed field, key domain, and value domain");

        let fixed = (FieldKey::symbol("fixed"), Value::int(1));
        let positive = make_record(&mut vm, vec![fixed.clone(), (FieldKey::symbol("extra"), Value::int(2))]);
        let wrong_key = make_record(&mut vm, vec![fixed.clone(), (FieldKey::string("extra"), Value::int(2))]);
        let wrong_value = make_record(&mut vm, vec![fixed, (FieldKey::symbol("extra"), Value::unit())]);
        assert_eq!(reflected_value_membership(&mut vm, positive, target), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, wrong_key, target), ReflectedMembership::NotMember);
        assert_eq!(reflected_value_membership(&mut vm, wrong_value, target), ReflectedMembership::NotMember);
    }

    #[test]
    fn keyed_record_metadata_membership_checks_extra_keys_and_values() {
        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);
        vm.typing_registry.register_nominal_binding(str_decl.clone(), vm.universe.classes.string_class);
        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl });
        let open = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedUnconstrained { key_type: int_t },
        }));
        let typed = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([]),
            remainder: AnonymousRecordRemainderRef::KeyedTyped {
                key_type: int_t,
                value_type: str_t,
            },
        }));
        let pool = b.register_into(&mut vm);
        let hi = Value::obj(vm.heap.alloc_string("hi".into()));
        let good = make_record(&mut vm, vec![(FieldKey::int(telos_semantic::scalar::StaticInt::Small(1)), hi)]);
        let wrong_key = make_record(&mut vm, vec![(FieldKey::string("1"), hi)]);
        let wrong_value = make_record(&mut vm, vec![(FieldKey::int(telos_semantic::scalar::StaticInt::Small(1)), Value::int(7))]);
        for (value, ty, expected) in [
            (good, open, ReflectedMembership::Member),
            (good, typed, ReflectedMembership::Member),
            (wrong_key, open, ReflectedMembership::NotMember),
            (wrong_key, typed, ReflectedMembership::NotMember),
            (wrong_value, open, ReflectedMembership::Member),
            (wrong_value, typed, ReflectedMembership::NotMember),
        ] {
            assert_eq!(reflected_value_membership(&mut vm, value, RuntimeTypeRef::Base { pool, node: ty }), expected);
        }
    }

    #[test]
    fn callable_membership_distinguishes_bound_method_and_unbound_method() {
        fn noop_prim(_: &mut VM, _: &Value, _: &[Value]) -> crate::error::VmDriveResult<Value> {
            Ok(Value::unit())
        }

        let mut vm = VM::new();
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        vm.typing_registry.register_nominal_binding(int_decl.clone(), vm.universe.classes.int_class);

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let int_to_int_t = b.add_type(TypeNode::Callable(CallableTypeRef {
            parameters: Box::new([CallableParamRef {
                label: None,
                ty: int_t,
                rest: false,
                rest_mode: None,
                rest_value: None,
            }]),
            return_type: int_t,
        }));
        b.callables.push(CallableSemanticRecord {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(int_decl.clone()),
                selector: "inc:".into(),
                side: StableDispatchSide::Instance,
            },
            generic_signature: None,
            parameters: Box::new([CallableParameterRecord {
                index: 0,
                local_name: "x".into(),
                external_label: None,
                rest: RestModeRef::None,
                role: None,
                ty: PublishedTypeSlot::Known {
                    form: int_t,
                    authority: PublishedTypeAuthority::DeclaredAnnotation,
                },
                source: None,
            }]),
            return_type: PublishedTypeSlot::Known {
                form: int_t,
                authority: PublishedTypeAuthority::DeclaredAnnotation,
            },
            declared_return_type: None,
            static_call_contract: Some(StaticCallContractRef::RuntimeOrdinary),
            is_final: Some(false),
            is_intrinsic: Some(false),
            source: None,
        });
        b.declarations.push(DeclarationTypeRecord {
            declaration: int_decl,
            flags: DeclarationTypeFlags::default(),
            kind: KindNodeId(0),
            form: int_t,
            generic_signature: None,
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            algebraic: None,
            source: None,
        });
        let pool = b.register_into(&mut vm);

        let sel = vm.interner.intern("inc:");
        let method_id = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_positional_primitive(
            sel,
            crate::method::SignatureKind::Method(1),
            noop_prim,
            vm.universe.classes.int_class,
        ))));
        vm.typing_registry.method_semantics.insert(
            method_id,
            crate::typing::side_table::RuntimeCallableRef {
                pool,
                record: telos_type_meta::declaration::CallableRecordId(0),
            },
        );
        let bound_id = vm.heap.alloc(Object::BoundMethod(Box::new(crate::heap::BoundMethodObject {
            method: method_id,
            route_arms: None,
            receiver: Value::int(10),
            conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        })));

        let target = RuntimeTypeRef::Base { pool, node: int_to_int_t };
        let viewer = ModuleId::universe(ModulePath::from_components([ModuleComponent::from_identifier("app").expect("app")]));
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, Value::obj(method_id), target, Some(&viewer)),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, Value::obj(bound_id), target, Some(&viewer)),
            ReflectedMembership::Member
        );
    }

    mod tuple_oracle {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../telos-semantic/tests/support/tuple_oracle.rs"));
    }

    #[test]
    fn tuple_production_runtime_matches_independent_oracle() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode as N, RuntimePackRemainder as R, RuntimeTupleElement};
        use std::collections::HashMap;
        let corpus = tuple_oracle::load();
        let mut vm = VM::new_kernel();
        let mut builder = MetaBuilder::new();
        let mut atoms = HashMap::new();
        for (name, key, class) in [
            ("Int", UniverseKey::Int, vm.universe.classes.int_class),
            ("String", UniverseKey::String, vm.universe.classes.string_class),
            ("Bool", UniverseKey::Bool, vm.universe.classes.bool_class),
            ("Symbol", UniverseKey::Symbol, vm.universe.classes.symbol_class),
            ("Other", UniverseKey::Float, vm.universe.classes.float_class),
        ] {
            let declaration = to_stable_declaration(&universe_declaration(key));
            vm.typing_registry.register_nominal_binding(declaration.clone(), class);
            atoms.insert(name.to_owned(), builder.add_type(TypeNode::Nominal { declaration }));
        }
        atoms.insert("Any".into(), builder.add_type(TypeNode::Any));
        atoms.insert("Never".into(), builder.add_type(TypeNode::Never));
        let unit = builder.add_type(TypeNode::Unit);
        fn payload(builder: &mut MetaBuilder, atoms: &mut HashMap<String, TypeNodeId>, text: &str) -> TypeNodeId {
            if let Some(id) = atoms.get(text) {
                return *id;
            }
            let members = text.split('|').map(|name| atoms[name]).collect::<Box<[_]>>();
            let id = builder.add_type(TypeNode::Union(members));
            atoms.insert(text.to_owned(), id);
            id
        }
        use AnonymousTupleRemainderRef as M;
        let mut descriptors = Vec::new();
        for s in &corpus.shapes {
            let mut elements = Vec::new();
            for ty in &s.p {
                elements.push(TupleElementRef {
                    label: None,
                    ty: payload(&mut builder, &mut atoms, ty),
                    presence: StructuralMemberPresenceRef::Required,
                });
            }
            for (label, ty) in &s.l {
                elements.push(TupleElementRef {
                    label: Some(tuple_oracle::label(label).into()),
                    ty: payload(&mut builder, &mut atoms, ty),
                    presence: StructuralMemberPresenceRef::Required,
                });
            }
            let mut tail = |text: &Option<String>| match text.as_deref() {
                None | Some("Never") => M::None,
                Some(ty) => M::Typed(payload(&mut builder, &mut atoms, ty)),
            };
            let pos = tail(&s.pt);
            let lab = tail(&s.lt);
            let elements = elements.into_boxed_slice();
            let node = if pos == M::None && lab == M::None {
                if elements.is_empty() {
                    unit
                } else {
                    builder.add_type(TypeNode::Tuple(elements.clone()))
                }
            } else {
                builder.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
                    elements: elements.clone(),
                    positional_remainder: pos,
                    labeled_remainder: lab,
                }))
            };
            descriptors.push((node, elements, pos, lab));
        }
        let pool = builder.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let mut shapes = Vec::new();
        for (node, elements, pos, lab) in descriptors {
            let elements = elements
                .iter()
                .map(|el| RuntimeTupleElement {
                    label: el.label.clone(),
                    ty: base(el.ty),
                })
                .collect::<Box<[_]>>();
            let tail = |tail| match tail {
                M::None => R::None,
                M::Unconstrained => R::Unconstrained,
                M::Typed(ty) => R::Typed(base(ty)),
            };
            let overlay = if pos == M::None && lab == M::None {
                if elements.is_empty() { N::Special("Unit".into()) } else { N::Tuple(elements) }
            } else {
                N::OpenTuple {
                    elements,
                    positional_remainder: tail(pos),
                    labeled_remainder: tail(lab),
                }
            };
            let overlay = vm.runtime_typing_context.overlay.type_ref(overlay);
            shapes.push([base(node), overlay]);
        }
        // All four cross-representation directions use the production runtime relation.
        for (name, source, target, expected) in &corpus.relations {
            for left in shapes[*source] {
                for right in shapes[*target] {
                    assert_eq!(
                        crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, left, right),
                        Some(*expected),
                        "{name}: {left:?} <: {right:?}"
                    );
                }
            }
        }
        // Group by witness so its GC roots are scoped to a single concrete value.
        let mut checks = vec![Vec::new(); corpus.values.len()];
        for (value, shape, expected) in &corpus.memberships {
            checks[*value].push((*shape, *expected));
        }
        for (i, entries) in corpus.values.iter().enumerate() {
            let root_depth = vm.temp_root_depth();
            let mut elements = Vec::new();
            for (label, atom) in entries {
                let value = match atom.as_str() {
                    "Int" => Value::int(7),
                    "String" => vm.alloc_string_value("payload".into()),
                    "Bool" => Value::bool(true),
                    "Symbol" => Value::symbol(vm.interner.intern("payload")),
                    "Other" => Value::float(3.5),
                    _ => panic!("unknown oracle atom {atom}"),
                };
                vm.push_temp_root(value);
                elements.push((label.as_deref().map(tuple_oracle::label), value));
            }
            let value = make_tuple(&mut vm, elements);
            vm.push_temp_root(value);
            for &(shape, expected) in &checks[i] {
                let expected = if expected {
                    ReflectedMembership::Member
                } else {
                    ReflectedMembership::NotMember
                };
                for target in shapes[shape] {
                    assert_eq!(
                        reflected_value_membership(&mut vm, value, target),
                        expected,
                        "oracle value {i}, target {shape} {target:?}"
                    );
                }
            }
            vm.truncate_temp_roots(root_depth);
        }
        eprintln!(
            "production runtime relation: {} cases x 4; membership: {} cases x 2",
            corpus.relations.len(),
            corpus.memberships.len()
        );
    }

    #[test]
    fn tuple_forged_overlay_topology_cannot_grant_membership() {
        use crate::typing::handle::RuntimeOverlayTypeId;
        use crate::typing::overlay::{RuntimeOverlayTypeNode as N, RuntimeTupleElement};
        let mut vm = VM::new_kernel();
        let any = vm.runtime_typing_context.overlay.type_ref(N::Special("Any".into()));
        let value = make_tuple(&mut vm, vec![(None, Value::int(1)), (Some("name"), Value::int(2))]);
        let target = RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(vm.runtime_typing_context.overlay.types.len() as u32));
        // Deliberately bypass the checked interner to exercise the defensive consumer.
        vm.runtime_typing_context.overlay.types.push(N::Tuple(Box::new([
            RuntimeTupleElement {
                label: Some("name".into()),
                ty: any,
            },
            RuntimeTupleElement { label: None, ty: any },
        ])));
        assert_eq!(reflected_value_membership(&mut vm, value, target), ReflectedMembership::Unavailable);
    }

    #[test]
    fn labeled_tuple_static_value_membership_checks_order_and_both_lanes() {
        let mut vm = VM::new_kernel();
        let mut builder = MetaBuilder::new();
        let one = builder.add_val(StaticValueNode::Int(StaticInt::Small(1)));
        let two = builder.add_val(StaticValueNode::Int(StaticInt::Small(2)));
        let three = builder.add_val(StaticValueNode::Int(StaticInt::Small(3)));
        let four = builder.add_val(StaticValueNode::Int(StaticInt::Small(4)));
        let node = builder.add_val(StaticValueNode::LabeledTuple {
            positionals: Box::new([one, two]),
            labeled: Box::new([("x".into(), three), ("y".into(), four)]),
        });
        let pool = builder.register_into(&mut vm);
        let mut steps = 0;
        assert!(certify_total_static_value_node(&vm, pool, node, 0, &mut steps).unwrap());
        assert_eq!(steps, 5);
        let elements = |first: &'static str, second: &'static str| {
            vec![
                (None, Value::int(1)),
                (None, Value::int(2)),
                (Some(first), Value::int(3)),
                (Some(second), Value::int(4)),
            ]
        };
        let matching = make_tuple(&mut vm, elements("x", "y"));
        let swapped = make_tuple(&mut vm, elements("y", "x"));
        let renamed = make_tuple(&mut vm, elements("x", "z"));
        let pack = make_pack(&mut vm, elements("x", "y"));
        assert_eq!(value_matches_static_value_node(&mut vm, matching, pool, node), ReflectedMembership::Member);
        // Stable Tuples spec 34 retires separate proper Pack identity.
        assert_eq!(value_matches_static_value_node(&mut vm, pack, pool, node), ReflectedMembership::Member);
        let mut reversed = elements("x", "y");
        reversed.swap(0, 1);
        let reversed = make_pack(&mut vm, reversed);
        for value in [swapped, renamed, reversed] {
            assert_eq!(value_matches_static_value_node(&mut vm, value, pool, node), ReflectedMembership::NotMember);
        }
    }

    #[test]
    fn tuple_ordered_membership_base_and_overlay() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimePackRemainder, RuntimeTupleElement};
        let mut vm = VM::new_kernel();
        let string_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        let bool_decl = to_stable_declaration(&universe_declaration(UniverseKey::Bool));
        vm.typing_registry
            .register_nominal_binding(string_decl.clone(), vm.universe.classes.string_class);
        vm.typing_registry.register_nominal_binding(bool_decl.clone(), vm.universe.classes.bool_class);
        let mut b = MetaBuilder::new();
        let string = b.add_type(TypeNode::Nominal { declaration: string_decl });
        let boolean = b.add_type(TypeNode::Nominal { declaration: bool_decl });
        let field = |name: &str, ty| TupleElementRef {
            label: Some(name.into()),
            ty,
            presence: StructuralMemberPresenceRef::Required,
        };
        let closed = b.add_type(TypeNode::Tuple(Box::new([field("name", string), field("ready", boolean)])));
        let open = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([field("name", string)]),
            positional_remainder: AnonymousTupleRemainderRef::None,
            labeled_remainder: AnonymousTupleRemainderRef::Typed(boolean),
        }));
        let empty_prefix = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([]),
            positional_remainder: AnonymousTupleRemainderRef::Typed(string),
            labeled_remainder: AnonymousTupleRemainderRef::Unconstrained,
        }));
        let record = b.add_type(TypeNode::Record(Box::new([
            RecordFieldRef {
                key: to_field_key_ref(&FieldKey::symbol("name")),
                ty: string,
                presence: StructuralMemberPresenceRef::Required,
            },
            RecordFieldRef {
                key: to_field_key_ref(&FieldKey::symbol("ready")),
                ty: boolean,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let unresolved = b.add_type(TypeNode::Nominal {
            declaration: to_stable_declaration(&telos_semantic::identity::DeclarationId::new(
                telos_modules::identity::ModuleId::universe_root(),
                "UnregisteredTupleTestType".into(),
            )),
        });
        let unresolved_open = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([field("name", unresolved)]),
            positional_remainder: AnonymousTupleRemainderRef::None,
            labeled_remainder: AnonymousTupleRemainderRef::Typed(boolean),
        }));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let overlay_field = |name: &str, ty| RuntimeTupleElement { label: Some(name.into()), ty };
        let overlay_closed = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            overlay_field("name", base(string)),
            overlay_field("ready", base(boolean)),
        ])));
        let overlay_open = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([overlay_field("name", base(string))]),
            positional_remainder: RuntimePackRemainder::None,
            labeled_remainder: RuntimePackRemainder::Typed(base(boolean)),
        });
        let name = vm.alloc_string_value("Altun".into());
        let ordered = make_tuple(&mut vm, vec![(Some("name"), name), (Some("ready"), Value::bool(true))]);
        let reordered = make_tuple(&mut vm, vec![(Some("ready"), Value::bool(true)), (Some("name"), name)]);
        let wrong_payload = make_tuple(&mut vm, vec![(Some("name"), Value::bool(true)), (Some("ready"), name)]);
        let only_name = make_tuple(&mut vm, vec![(Some("name"), name)]);
        for target in [base(closed), base(open), overlay_closed, overlay_open] {
            assert_eq!(reflected_value_membership(&mut vm, ordered, target), ReflectedMembership::Member);
            assert_eq!(reflected_value_membership(&mut vm, reordered, target), ReflectedMembership::NotMember);
            assert_eq!(reflected_value_membership(&mut vm, wrong_payload, target), ReflectedMembership::NotMember);
            assert_eq!(reflected_value_membership(&mut vm, Value::unit(), target), ReflectedMembership::NotMember);
        }
        for target in [base(open), overlay_open] {
            assert_eq!(reflected_value_membership(&mut vm, only_name, target), ReflectedMembership::Member);
        }
        assert_eq!(
            reflected_value_membership(&mut vm, Value::unit(), base(empty_prefix)),
            ReflectedMembership::Member
        );
        let bad_tail = make_tuple(&mut vm, vec![(Some("name"), name), (Some("ready"), name)]);
        assert_eq!(reflected_value_membership(&mut vm, bad_tail, base(open)), ReflectedMembership::NotMember);
        assert_eq!(
            reflected_value_membership(&mut vm, ordered, base(unresolved_open)),
            ReflectedMembership::Unavailable
        );
        assert_eq!(
            reflected_value_membership(&mut vm, bad_tail, base(unresolved_open)),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership(&mut vm, reordered, base(unresolved_open)),
            ReflectedMembership::NotMember
        );
        let record_a = make_record(&mut vm, vec![(FieldKey::symbol("name"), name), (FieldKey::symbol("ready"), Value::bool(true))]);
        let record_b = make_record(&mut vm, vec![(FieldKey::symbol("ready"), Value::bool(true)), (FieldKey::symbol("name"), name)]);
        for value in [record_a, record_b] {
            assert_eq!(reflected_value_membership(&mut vm, value, base(record)), ReflectedMembership::Member);
        }
    }

    #[test]
    fn open_pack_membership_validates_fixed_elements_and_typed_remainders() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimePackRemainder, RuntimeTupleElement};

        let mut vm = VM::new();
        let int_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: vm.universe.classes.int_class,
        });
        let string_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: vm.universe.classes.string_class,
        });
        let open_pack_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenPack {
            elements: Box::new([
                RuntimeTupleElement { label: None, ty: int_ty },
                RuntimeTupleElement {
                    label: Some("tag".into()),
                    ty: string_ty,
                },
            ]),
            positional_remainder: RuntimePackRemainder::Typed(int_ty),
            labeled_remainder: RuntimePackRemainder::Typed(string_ty),
        });

        let make_pack = |vm: &mut VM, pos: Vec<Value>, labeled: Vec<(&str, Value)>| {
            let labeled = labeled.into_iter().map(|(k, v)| (vm.interner.intern(k), v)).collect::<Vec<_>>();
            crate::product::finish_pack_value(vm, pos, labeled).expect("pack")
        };

        let tag_str = vm.alloc_string_value("ok".into());
        let extra_str = vm.alloc_string_value("extra".into());

        let valid = make_pack(
            &mut vm,
            vec![Value::int(1), Value::int(2), Value::int(3)],
            vec![("tag", tag_str), ("meta", extra_str)],
        );
        assert_eq!(reflected_value_membership(&mut vm, valid, open_pack_ty), ReflectedMembership::Member);

        let missing_fixed_label = make_pack(&mut vm, vec![Value::int(1)], vec![("meta", extra_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, missing_fixed_label, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let wrong_pos_tail = make_pack(&mut vm, vec![Value::int(1), extra_str], vec![("tag", tag_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, wrong_pos_tail, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let wrong_labeled_tail = make_pack(&mut vm, vec![Value::int(1)], vec![("tag", tag_str), ("count", Value::int(7))]);
        assert_eq!(
            reflected_value_membership(&mut vm, wrong_labeled_tail, open_pack_ty),
            ReflectedMembership::NotMember
        );

        let unconstrained_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenPack {
            elements: Box::new([]),
            positional_remainder: RuntimePackRemainder::Unconstrained,
            labeled_remainder: RuntimePackRemainder::None,
        });
        let pos_only = make_pack(&mut vm, vec![Value::int(1), extra_str], vec![]);
        assert_eq!(reflected_value_membership(&mut vm, pos_only, unconstrained_ty), ReflectedMembership::Member);
        let with_unexpected_label = make_pack(&mut vm, vec![Value::int(1)], vec![("tag", tag_str)]);
        assert_eq!(
            reflected_value_membership(&mut vm, with_unexpected_label, unconstrained_ty),
            ReflectedMembership::NotMember
        );
    }

    #[test]
    fn runtime_test_carriers_admit_structural_and_exact_targets_and_refuse_uncertified() {
        use telos_type_meta::type_node::{OpenRecordTypeRef, RecordFieldRef, StructuralMemberPresenceRef, TupleElementRef};

        let mut vm = VM::new();
        let int_class = vm.universe.classes.int_class;
        let string_class = vm.universe.classes.string_class;
        let int_decl = vm.typing_registry.declaration_for_nominal(int_class).expect("Int decl").clone();
        let string_decl = vm.typing_registry.declaration_for_nominal(string_class).expect("String decl").clone();

        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let string_t = b.add_type(TypeNode::Nominal { declaration: string_decl });
        let tuple_t = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: string_t,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let record_t = b.add_type(TypeNode::Record(Box::new([RecordFieldRef {
            key: to_field_key_ref(&FieldKey::symbol("id")),
            ty: int_t,
            presence: StructuralMemberPresenceRef::Required,
        }])));
        let exact_str_val = b.add_val(StaticValueNode::String("ok".into()));
        let exact_str_t = b.add_type(TypeNode::Exact(exact_str_val));
        let exact_type_val = b.add_val(StaticValueNode::Type(int_t));
        let exact_type_t = b.add_type(TypeNode::Exact(exact_type_val));
        let open_record_t = b.add_type(TypeNode::OpenRecord(OpenRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: to_field_key_ref(&FieldKey::symbol("id")),
                ty: int_t,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            tail: telos_type_meta::StableTypeParameterRef {
                owner: telos_type_meta::StableTypeParameterOwnerRef::Declaration(int_decl),
                index: 0,
            },
        }));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };

        // 1. Tuple (Int, String) is certified, roots Int + String, and decides membership totally.
        let tuple_carrier = runtime_descriptor(&mut vm, base(tuple_t));
        let tuple_witness = admit_runtime_test_value(&mut vm, tuple_carrier, base(any_t))
            .expect("tuple admission")
            .expect("closed tuple of certified types must admit");
        persist_test_witness(&mut vm, tuple_carrier, tuple_witness).expect("persist tuple witness");
        let tuple_obj = tuple_carrier.as_obj().unwrap();
        let tuple_roots = vm.heap.runtime_test_evidence(tuple_obj).expect("retained witness");
        assert!(tuple_roots.class_roots.contains(&int_class));
        assert!(tuple_roots.class_roots.contains(&string_class));
        let ok_str = vm.alloc_string_value("ok".into());
        let good_tuple = crate::product::finish_tuple(&mut vm, vec![Value::int(7), ok_str], vec![]).expect("tuple");
        let bad_tuple = crate::product::finish_tuple(&mut vm, vec![ok_str, Value::int(7)], vec![]).expect("tuple");
        assert!(runtime_test_admits(&mut vm, tuple_carrier, base(any_t), good_tuple).unwrap());
        assert!(!runtime_test_admits(&mut vm, tuple_carrier, base(any_t), bad_tuple).unwrap());

        // 2. Closed Record { id: Int } is certified and decides membership totally.
        let record_carrier = runtime_descriptor(&mut vm, base(record_t));
        let record_witness = admit_runtime_test_value(&mut vm, record_carrier, base(any_t))
            .expect("record admission")
            .expect("closed record of certified types must admit");
        persist_test_witness(&mut vm, record_carrier, record_witness).expect("persist record witness");
        let good_record = crate::product::finish_record(&mut vm, vec![(FieldKey::symbol("id"), Value::int(1))]).expect("record");
        let bad_record = crate::product::finish_record(&mut vm, vec![(FieldKey::symbol("id"), ok_str)]).expect("record");
        assert!(runtime_test_admits(&mut vm, record_carrier, base(any_t), good_record).unwrap());
        assert!(!runtime_test_admits(&mut vm, record_carrier, base(any_t), bad_record).unwrap());

        // 3. Exact scalar "ok" is certified; Exact(Type(Int)) and OpenRecord are cleanly refused (None).
        let exact_str_carrier = runtime_descriptor(&mut vm, base(exact_str_t));
        let exact_witness = admit_runtime_test_value(&mut vm, exact_str_carrier, base(any_t))
            .expect("exact string admission")
            .expect("exact scalar string must admit");
        assert!(exact_witness.admits(&mut vm, ok_str).unwrap());
        let other_str = vm.alloc_string_value("no".into());
        assert!(!exact_witness.admits(&mut vm, other_str).unwrap());

        let exact_type_carrier = runtime_descriptor(&mut vm, base(exact_type_t));
        assert!(
            admit_runtime_test_value(&mut vm, exact_type_carrier, base(any_t))
                .expect("clean refusal")
                .is_none(),
            "exact Type value must not be certified until canonical_type_eq totality is established"
        );
        let open_record_carrier = runtime_descriptor(&mut vm, base(open_record_t));
        assert!(
            admit_runtime_test_value(&mut vm, open_record_carrier, base(any_t))
                .expect("clean refusal")
                .is_none(),
            "OpenRecord must be refused cleanly by asTest"
        );
    }

    #[test]
    fn applied_membership_preserves_missing_specialization_as_unavailable() {
        use telos_type_meta::type_node::StaticArgumentRef;
        let mut vm = VM::new_kernel();
        let declaration = StableDeclarationRef {
            module: to_stable_declaration(&universe_declaration(UniverseKey::Option)).module,
            path: Box::new(["EvidenceBox".into()]),
        };
        let class = crate::universe::core_classes::make_core_class(
            &mut vm.heap,
            "EvidenceBox",
            vm.universe.classes.object_class,
            vm.universe.classes.metaclass_class,
        );
        vm.typing_registry.register_nominal_binding(declaration.clone(), class);
        let mut b = MetaBuilder::new();
        let unit = b.add_type(TypeNode::Unit);
        let any = b.add_type(TypeNode::Any);
        let origin = b.add_type(TypeNode::Nominal { declaration });
        let exact = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(unit)]),
        });
        let other = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(any)]),
        });
        let erased = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::DynamicType]),
        });
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let instance = |vm: &mut VM| Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(class, 0))));
        let bare = instance(&mut vm);
        let matching = instance(&mut vm);
        let mismatching = instance(&mut vm);
        let incomplete = instance(&mut vm);
        vm.retain_value_runtime_type(matching, base(exact));
        vm.retain_value_runtime_type(mismatching, base(other));
        vm.retain_value_runtime_type(incomplete, base(erased));

        assert_eq!(reflected_value_membership(&mut vm, bare, base(exact)), ReflectedMembership::Unavailable);
        assert_eq!(reflected_value_membership(&mut vm, incomplete, base(exact)), ReflectedMembership::Unavailable);
        assert_eq!(reflected_value_membership(&mut vm, matching, base(exact)), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, mismatching, base(exact)), ReflectedMembership::NotMember);
        assert_eq!(reflected_value_membership(&mut vm, bare, base(erased)), ReflectedMembership::Member);
        assert!(
            !certify_total_target(&vm, base(exact), 0, &mut HashSet::new()).unwrap(),
            "a partial subject-specific membership relation is not total TestOf evidence"
        );
        assert!(decided_membership(ReflectedMembership::Unavailable).is_err());
    }

    #[test]
    fn certify_total_target_handles_exact_data_variant_and_all_dynamic_applied() {
        use std::collections::HashSet;
        use telos_type_meta::identity::{StableDataComponentRef, StableVariantFieldRef, StableVariantRef};
        use telos_type_meta::type_node::StaticArgumentRef;

        let mut vm = VM::new();
        let int_class = vm.universe.classes.int_class;
        let int_decl = vm.typing_registry.declaration_for_nominal(int_class).expect("Int decl").clone();
        let option_decl = to_stable_declaration(&universe_declaration(UniverseKey::Option));
        let box_decl = StableDeclarationRef {
            module: int_decl.module.clone(),
            path: Box::from([Box::from("TestDynamicBox")]),
        };
        let box_class = crate::universe::core_classes::make_core_class(
            &mut vm.heap,
            "TestDynamicBox",
            vm.universe.classes.object_class,
            vm.universe.classes.metaclass_class,
        );
        vm.typing_registry.register_nominal_binding(box_decl.clone(), box_class);

        let foreign_decl = StableDeclarationRef {
            module: int_decl.module.clone(),
            path: Box::from([Box::from("UnregisteredThing")]),
        };

        let mut b = MetaBuilder::new();
        let any_t = b.add_type(TypeNode::Any);
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let type_form_t = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let unary_kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([telos_type_meta::kind::ParameterNode {
                    mode: telos_type_meta::kind::BinderModeRef::Single,
                    element: type_form_t,
                }]),
                result: type_form_t,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let box_form = TypeNodeId(b.types.len() as u32);
        b.types.push(TypeNodeEntry {
            kind: unary_kind,
            form: TypeNode::Nominal { declaration: box_decl.clone() },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let applied_dynamic = b.add_type(TypeNode::Applied {
            origin: box_form,
            arguments: Box::new([StaticArgumentRef::DynamicType]),
        });
        let applied_concrete = b.add_type(TypeNode::Applied {
            origin: box_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });

        let seven_val = b.add_val(StaticValueNode::Int(StaticInt::from(7)));
        let registered_data_val = b.add_val(StaticValueNode::Data {
            owner: int_decl.clone(),
            result_type: int_t,
            components: Box::new([(
                StableDataComponentRef {
                    owner: int_decl.clone(),
                    index: 0,
                },
                seven_val,
            )]),
        });
        let exact_registered_data = b.add_type(TypeNode::Exact(registered_data_val));

        let unregistered_data_val = b.add_val(StaticValueNode::Data {
            owner: foreign_decl.clone(),
            result_type: any_t,
            components: Box::new([]),
        });
        let exact_unregistered_data = b.add_type(TypeNode::Exact(unregistered_data_val));

        let some_ref = StableVariantRef {
            owner: option_decl.clone(),
            selector: "Some(_)".into(),
        };
        let registered_variant_val = b.add_val(StaticValueNode::Variant {
            variant: some_ref.clone(),
            result_type: any_t,
            fields: Box::new([(StableVariantFieldRef { variant: some_ref, index: 0 }, seven_val)]),
        });
        let exact_registered_variant = b.add_type(TypeNode::Exact(registered_variant_val));

        let missing_variant_ref = StableVariantRef {
            owner: foreign_decl,
            selector: "Ghost(_)".into(),
        };
        let unregistered_variant_val = b.add_val(StaticValueNode::Variant {
            variant: missing_variant_ref.clone(),
            result_type: any_t,
            fields: Box::new([]),
        });
        let exact_unregistered_variant = b.add_type(TypeNode::Exact(unregistered_variant_val));

        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };

        assert!(certify_total_target(&vm, base(applied_dynamic), 0, &mut HashSet::new()).unwrap());
        let carrier = runtime_descriptor(&mut vm, base(applied_dynamic));
        persist_test_witness(
            &mut vm,
            carrier,
            RuntimeTestWitness {
                target: base(applied_dynamic),
                bound: base(any_t),
            },
        )
        .expect("retain all-Dynamic application test evidence");
        let evidence = vm.heap.runtime_test_evidence(carrier.as_obj().unwrap()).expect("retained application witness");
        assert!(evidence.class_roots().contains(&box_class), "certified applied origin must be GC-rooted");

        assert!(!certify_total_target(&vm, base(applied_concrete), 0, &mut HashSet::new()).unwrap());
        assert!(certify_total_target(&vm, base(exact_registered_data), 0, &mut HashSet::new()).unwrap());
        assert!(!certify_total_target(&vm, base(exact_unregistered_data), 0, &mut HashSet::new()).unwrap());
        assert!(certify_total_target(&vm, base(exact_registered_variant), 0, &mut HashSet::new()).unwrap());
        assert!(!certify_total_target(&vm, base(exact_unregistered_variant), 0, &mut HashSet::new()).unwrap());
    }

    #[test]
    fn r09_transitive_superclass_projection_and_missing_link_unavailable() {
        use telos_type_meta::declaration::DeclarationTypeFlags;
        use telos_type_meta::generic::{
            GenericParameterModeRef, GenericSignatureRecord, GenericSignatureRecordId, StableTypeParameterOwnerRef, StableTypeParameterRef,
            TypeParameterRecord, VarianceRef,
        };
        use telos_type_meta::identity::{StableModuleRef, StableProjectRef};
        use telos_type_meta::kind::{BinderModeRef, KindNode, ParameterNode};
        use telos_type_meta::type_node::StaticArgumentRef;

        let mut vm = VM::new_kernel();
        let object_class = vm.universe.classes.object_class;
        let int_class = vm.universe.classes.int_class;
        let string_class = vm.universe.classes.string_class;
        let list_class = vm.universe.classes.list_class;

        let make_class = |vm: &mut VM, name: &str, super_cls: ClassId| -> ClassId {
            crate::universe::core_classes::make_core_class(&mut vm.heap, name, super_cls, vm.universe.classes.metaclass_class)
        };
        let a_class = make_class(&mut vm, "A", object_class);
        let b_class = make_class(&mut vm, "B", a_class);
        let c_class = make_class(&mut vm, "C", b_class);
        let broken_mid = make_class(&mut vm, "BrokenMid", a_class);
        let broken_sub = make_class(&mut vm, "BrokenSub", broken_mid);

        let app_module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
            },
            path: Box::new(["membership_regression".into()]),
        };
        let decl = |name: &str| StableDeclarationRef {
            module: app_module.clone(),
            path: Box::new([name.into()]),
        };
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        let list_decl = to_stable_declaration(&universe_declaration(UniverseKey::List));
        let a_decl = decl("A");
        let b_decl = decl("B");
        let c_decl = decl("C");
        let broken_mid_decl = decl("BrokenMid");
        let broken_sub_decl = decl("BrokenSub");

        for (d, c) in [
            (&int_decl, int_class),
            (&str_decl, string_class),
            (&list_decl, list_class),
            (&a_decl, a_class),
            (&b_decl, b_class),
            (&c_decl, c_class),
            (&broken_mid_decl, broken_mid),
            (&broken_sub_decl, broken_sub),
        ] {
            vm.typing_registry.register_nominal_binding(d.clone(), c);
        }

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl.clone() });
        let type_form_t = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let unary_kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([ParameterNode {
                    mode: BinderModeRef::Single,
                    element: type_form_t,
                }]),
                result: type_form_t,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let add_unary = |b: &mut MetaBuilder, d: &StableDeclarationRef| -> TypeNodeId {
            let id = TypeNodeId(b.types.len() as u32);
            b.types.push(TypeNodeEntry {
                kind: unary_kind,
                form: TypeNode::Nominal { declaration: d.clone() },
                structural_fingerprint: Fingerprint128::ZERO,
            });
            id
        };
        let list_form = add_unary(&mut b, &list_decl);
        let a_form = add_unary(&mut b, &a_decl);
        let b_form = add_unary(&mut b, &b_decl);
        let broken_mid_form = add_unary(&mut b, &broken_mid_decl);
        let c_form = b.add_type(TypeNode::Nominal { declaration: c_decl.clone() });
        let broken_sub_form = b.add_type(TypeNode::Nominal {
            declaration: broken_sub_decl.clone(),
        });

        let param_b_t = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(b_decl.clone()),
            index: 0,
        };
        b.parameters.push(TypeParameterRecord {
            id: param_b_t.clone(),
            name: "T".into(),
            kind: KindNodeId(0),
            variance: VarianceRef::Invariant,
            mode: GenericParameterModeRef::Single,
            source: None,
        });
        let sig_b = GenericSignatureRecordId(b.generic_signatures.len() as u32);
        b.generic_signatures.push(GenericSignatureRecord {
            owner: StableTypeParameterOwnerRef::Declaration(b_decl.clone()),
            parameters: Box::new([param_b_t.clone()]),
            constraints: Box::new([]),
        });
        let param_b_t_node = b.add_type(TypeNode::Parameter(param_b_t));
        let list_of_t = b.add_type(TypeNode::Applied {
            origin: list_form,
            arguments: Box::new([StaticArgumentRef::Term(param_b_t_node)]),
        });
        let a_of_list_t = b.add_type(TypeNode::Applied {
            origin: a_form,
            arguments: Box::new([StaticArgumentRef::Term(list_of_t)]),
        });
        let b_of_int = b.add_type(TypeNode::Applied {
            origin: b_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });
        let list_of_int = b.add_type(TypeNode::Applied {
            origin: list_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });
        let list_of_str = b.add_type(TypeNode::Applied {
            origin: list_form,
            arguments: Box::new([StaticArgumentRef::Term(str_t)]),
        });
        let a_of_list_int = b.add_type(TypeNode::Applied {
            origin: a_form,
            arguments: Box::new([StaticArgumentRef::Term(list_of_int)]),
        });
        let a_of_list_str = b.add_type(TypeNode::Applied {
            origin: a_form,
            arguments: Box::new([StaticArgumentRef::Term(list_of_str)]),
        });
        let broken_mid_of_int = b.add_type(TypeNode::Applied {
            origin: broken_mid_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });

        let add_decl = |b: &mut MetaBuilder,
                        d: StableDeclarationRef,
                        kind: KindNodeId,
                        form: TypeNodeId,
                        sig: Option<GenericSignatureRecordId>,
                        sup: Option<TypeNodeId>| {
            b.declarations.push(DeclarationTypeRecord {
                declaration: d,
                form,
                kind,
                generic_signature: sig,
                superclass_template: sup,
                instance_callables: Box::new([]),
                class_callables: Box::new([]),
                instance_fields: Box::new([]),
                class_fields: Box::new([]),
                flags: DeclarationTypeFlags::default(),
                algebraic: None,
                source: None,
            });
        };
        let sig_a = b.add_invariant_signature(&a_decl, &["T"]);
        let sig_list = b.add_invariant_signature(&list_decl, &["T"]);
        let sig_broken_mid = b.add_invariant_signature(&broken_mid_decl, &["T"]);
        add_decl(&mut b, list_decl, unary_kind, list_form, Some(sig_list), None);
        add_decl(&mut b, a_decl, unary_kind, a_form, Some(sig_a), None);
        add_decl(&mut b, b_decl, unary_kind, b_form, Some(sig_b), Some(a_of_list_t));
        add_decl(&mut b, c_decl, KindNodeId(0), c_form, None, Some(b_of_int));
        // BrokenMid<T> lacks superclass_template to A!
        add_decl(&mut b, broken_mid_decl, unary_kind, broken_mid_form, Some(sig_broken_mid), None);
        add_decl(&mut b, broken_sub_decl, KindNodeId(0), broken_sub_form, None, Some(broken_mid_of_int));

        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };

        let c_inst = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(c_class, 0))));
        let erased_b_inst = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(b_class, 0))));
        let broken_inst = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(broken_sub, 0))));

        // Multi-hop C : B<Int>, B<T> : A<List<T>> certifies A<List<Int>> and refutes A<List<String>>.
        assert_eq!(reflected_value_membership(&mut vm, c_inst, base(a_of_list_int)), ReflectedMembership::Member);
        assert_eq!(reflected_value_membership(&mut vm, c_inst, base(a_of_list_str)), ReflectedMembership::NotMember);
        // Erased B instance has no specialization evidence -> Unavailable, never NotMember.
        assert_eq!(
            reflected_value_membership(&mut vm, erased_b_inst, base(a_of_list_int)),
            ReflectedMembership::Unavailable
        );
        // BrokenSub : BrokenMid<Int> where BrokenMid lacks superclass_template to A -> Unavailable, never NotMember.
        assert_eq!(
            reflected_value_membership(&mut vm, broken_inst, base(a_of_list_int)),
            ReflectedMembership::Unavailable
        );
    }

    #[test]
    fn r08_native_collection_and_existential_membership_retains_exact_evidence() {
        use telos_type_meta::type_node::StaticArgumentRef;

        let mut vm = VM::new_kernel();
        let list = to_stable_declaration(&universe_declaration(UniverseKey::List));
        let int = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let string = to_stable_declaration(&universe_declaration(UniverseKey::String));
        for (declaration, class) in [
            (list.clone(), vm.universe.classes.list_class),
            (int.clone(), vm.universe.classes.int_class),
            (string.clone(), vm.universe.classes.string_class),
        ] {
            vm.typing_registry.register_nominal_binding(declaration, class);
        }

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int });
        let string_t = b.add_type(TypeNode::Nominal { declaration: string });
        let kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let origin = b.add_type(TypeNode::Nominal { declaration: list.clone() });
        b.types[origin.0 as usize].kind = kind;
        let signature = b.add_invariant_signature(&list, &["T"]);
        b.declarations.push(DeclarationTypeRecord {
            declaration: list,
            form: origin,
            kind,
            generic_signature: Some(signature),
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            flags: DeclarationTypeFlags::default(),
            algebraic: None,
            source: None,
        });
        let list_int = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });
        let list_string = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(string_t)]),
        });
        let list_dynamic = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::DynamicType]),
        });
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        // Empty native lists intentionally have identical payloads: only
        // retained specialization, not a payload scan, decides membership.
        let ints = Value::obj(vm.heap.alloc_list(vec![]));
        let strings = Value::obj(vm.heap.alloc_list(vec![]));
        let erased = Value::obj(vm.heap.alloc_list(vec![]));
        vm.retain_value_runtime_type(ints, base(list_int));
        vm.retain_value_runtime_type(strings, base(list_string));

        // This representation probe exercises unwrapping, not trait dispatch.
        // No existential conformance operation is requested from the carrier.
        let wrapped = Value::existential(vm.heap.alloc(Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
            underlying: ints,
            evidence: crate::typing::conformance_environment::RuntimeExistentialEvidenceId::EMPTY,
        }))));
        for (value, expected) in [
            (ints, ReflectedMembership::Member),
            (strings, ReflectedMembership::NotMember),
            (erased, ReflectedMembership::Unavailable),
            (wrapped, ReflectedMembership::Member),
        ] {
            assert_eq!(reflected_value_membership(&mut vm, value, base(list_int)), expected);
            assert_eq!(reflected_value_membership(&mut vm, value, base(list_dynamic)), ReflectedMembership::Member);
        }
        assert!(!certify_total_target(&vm, base(list_int), 0, &mut HashSet::new()).unwrap());
        assert!(certify_total_target(&vm, base(list_dynamic), 0, &mut HashSet::new()).unwrap());
    }

    #[test]
    fn r08_exact_native_case_membership_checks_case_and_specialization() {
        use telos_type_meta::identity::StableVariantRef;
        use telos_type_meta::type_node::StaticArgumentRef;

        let mut vm = VM::new_kernel();
        let option_owner = universe_declaration(UniverseKey::Option);
        vm.ensure_canonical_universe_enum_registered(&option_owner).unwrap();
        let enum_id = vm.adt_registry.enum_by_declaration(&option_owner).unwrap();
        let option_class = vm.adt_registry.enum_descriptor(enum_id).unwrap().root_class;
        let option = to_stable_declaration(&option_owner);
        let int = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let string = to_stable_declaration(&universe_declaration(UniverseKey::String));
        for (declaration, class) in [
            (option.clone(), option_class),
            (int.clone(), vm.universe.classes.int_class),
            (string.clone(), vm.universe.classes.string_class),
        ] {
            vm.typing_registry.register_nominal_binding(declaration, class);
        }
        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int });
        let string_t = b.add_type(TypeNode::Nominal { declaration: string });
        let kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::LegacyArrow {
                parameters: Box::new([KindNodeId(0)]),
                result: KindNodeId(0),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let origin = b.add_type(TypeNode::Nominal { declaration: option.clone() });
        b.types[origin.0 as usize].kind = kind;
        let signature = b.add_invariant_signature(&option, &["T"]);
        b.declarations.push(DeclarationTypeRecord {
            declaration: option.clone(),
            form: origin,
            kind,
            generic_signature: Some(signature),
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            flags: DeclarationTypeFlags::default(),
            algebraic: None,
            source: None,
        });
        let opt_int = b.add_type(TypeNode::Applied {
            origin,
            arguments: Box::new([StaticArgumentRef::Term(int_t)]),
        });
        let variant = StableVariantRef {
            owner: option,
            selector: "Some(_)".into(),
        };
        let case = b.add_type(TypeNode::ExactCase {
            variant: variant.clone(),
            enum_type: opt_int,
        });
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let overlay = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::ExactCase {
            variant,
            enum_type: base(opt_int),
        });
        let some_int = build_exact_option(&mut vm, base(int_t), Some(Value::int(7))).unwrap();
        let text = vm.alloc_string_value("text".into());
        let some_string = build_exact_option(&mut vm, base(string_t), Some(text)).unwrap();
        let none_int = build_exact_option(&mut vm, base(int_t), None).unwrap();
        for target in [base(case), overlay] {
            assert_eq!(reflected_value_membership(&mut vm, some_int, target), ReflectedMembership::Member);
            assert_eq!(reflected_value_membership(&mut vm, some_string, target), ReflectedMembership::NotMember);
            assert_eq!(reflected_value_membership(&mut vm, none_int, target), ReflectedMembership::NotMember);
            assert_eq!(reflected_value_membership(&mut vm, Value::int(7), target), ReflectedMembership::NotMember);
            // Subject-specific membership does not imply total TestOf admission.
            assert!(!certify_total_target(&vm, target, 0, &mut HashSet::new()).unwrap());
        }
    }

    #[test]
    fn r12_runtime_expanded_certification_rechecks_shared_subtrees() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let unit = b.add_type(TypeNode::Unit);
        let tuple = |b: &mut MetaBuilder, children: &[TypeNodeId]| {
            b.add_type(TypeNode::Tuple(
                children
                    .iter()
                    .map(|ty| TupleElementRef {
                        label: None,
                        ty: *ty,
                        presence: StructuralMemberPresenceRef::Required,
                    })
                    .collect(),
            ))
        };
        let mut tree = unit;
        for _ in 0..15 {
            tree = tuple(&mut b, &[tree, tree]);
        }
        let boundary = tuple(&mut b, &[tree]);
        let excessive = tuple(&mut b, &[boundary]);
        let shared = tuple(&mut b, &[unit]);
        let mut deep = shared;
        for _ in 0..RUNTIME_TEST_MAX_DEPTH - 1 {
            deep = tuple(&mut b, &[deep]);
        }
        let depth_overflow = tuple(&mut b, &[shared, deep]);
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let mut steps = 0;
        assert!(certify_total_target_with_steps(&vm, base(boundary), 0, &mut HashSet::new(), &mut steps).unwrap());
        assert_eq!(steps, MAX_CERTIFY_STEPS);
        assert!(!certify_total_target(&vm, base(excessive), 0, &mut HashSet::new()).unwrap());
        assert!(certify_total_target(&vm, base(deep), 0, &mut HashSet::new()).unwrap());
        assert!(!certify_total_target(&vm, base(depth_overflow), 0, &mut HashSet::new()).unwrap());
    }

    #[test]
    fn r12_runtime_certification_charges_repeated_paths_and_exact_values() {
        let mut vm = VM::new_kernel();
        let mut b = MetaBuilder::new();
        let unit = b.add_type(TypeNode::Unit);
        let pair = b.add_type(TypeNode::Tuple(Box::new([
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
            TupleElementRef {
                label: None,
                ty: unit,
                presence: StructuralMemberPresenceRef::Required,
            },
        ])));
        let literal = b.add_val(StaticValueNode::Unit);
        let exact = b.add_type(TypeNode::Exact(literal));
        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };
        let mut steps = 0;
        assert!(certify_total_target_with_steps(&vm, base(pair), 0, &mut HashSet::new(), &mut steps).unwrap());
        assert_eq!(steps, 3, "each expanded traversal edge is charged");
        let mut steps = MAX_CERTIFY_STEPS - 2;
        assert!(!certify_total_target_with_steps(&vm, base(pair), 0, &mut HashSet::new(), &mut steps).unwrap());
        assert_eq!(steps, MAX_CERTIFY_STEPS);
        let mut steps = MAX_CERTIFY_STEPS - 1;
        assert!(!certify_total_target_with_steps(&vm, base(exact), 0, &mut HashSet::new(), &mut steps).unwrap());
        assert_eq!(steps, MAX_CERTIFY_STEPS);
        assert!(certify_total_target(&vm, base(unit), 64, &mut HashSet::new()).unwrap());
        assert!(!certify_total_target(&vm, base(unit), 65, &mut HashSet::new()).unwrap());
    }

    #[test]
    fn r08_r10_r11_mixed_wildcard_exact_case_and_structural_overlay_certification() {
        use telos_type_meta::declaration::DeclarationTypeFlags;
        use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};
        use telos_type_meta::identity::{StableModuleRef, StableProjectRef, StableVariantRef};
        use telos_type_meta::kind::{BinderModeRef, KindNode, ParameterNode};
        use telos_type_meta::type_node::StaticArgumentRef;
        use telos_type_meta::type_node::{AnonymousRecordTypeRef, OpenTupleTypeRef, RecordFieldRef, TupleElementRef};

        let mut vm = VM::new_kernel();
        let object_class = vm.universe.classes.object_class;
        let int_class = vm.universe.classes.int_class;
        let string_class = vm.universe.classes.string_class;
        let pair_class = crate::universe::core_classes::make_core_class(&mut vm.heap, "Pair", object_class, vm.universe.classes.metaclass_class);
        let opt_class = crate::universe::core_classes::make_core_class(&mut vm.heap, "Opt", object_class, vm.universe.classes.metaclass_class);

        let app_module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
            },
            path: Box::new(["membership_regression".into()]),
        };
        let decl = |name: &str| StableDeclarationRef {
            module: app_module.clone(),
            path: Box::new([name.into()]),
        };
        let int_decl = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let str_decl = to_stable_declaration(&universe_declaration(UniverseKey::String));
        let pair_decl = decl("Pair");
        let opt_decl = decl("Opt");
        vm.typing_registry.register_nominal_binding(int_decl.clone(), int_class);
        vm.typing_registry.register_nominal_binding(str_decl.clone(), string_class);
        vm.typing_registry.register_nominal_binding(pair_decl.clone(), pair_class);
        vm.typing_registry.register_nominal_binding(opt_decl.clone(), opt_class);

        let mut b = MetaBuilder::new();
        let int_t = b.add_type(TypeNode::Nominal { declaration: int_decl.clone() });
        let str_t = b.add_type(TypeNode::Nominal { declaration: str_decl.clone() });
        let type_form_t = b.add_type(TypeNode::TypeForm(KindNodeId(0)));
        let unary_kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([ParameterNode {
                    mode: BinderModeRef::Single,
                    element: type_form_t,
                }]),
                result: type_form_t,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let binary_kind = KindNodeId(b.kinds.len() as u32);
        b.kinds.push(KindNodeEntry {
            node: KindNode::Arrow {
                parameters: Box::new([
                    ParameterNode {
                        mode: BinderModeRef::Single,
                        element: type_form_t,
                    },
                    ParameterNode {
                        mode: BinderModeRef::Single,
                        element: type_form_t,
                    },
                ]),
                result: type_form_t,
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let pair_form = TypeNodeId(b.types.len() as u32);
        b.types.push(TypeNodeEntry {
            kind: binary_kind,
            form: TypeNode::Nominal {
                declaration: pair_decl.clone(),
            },
            structural_fingerprint: Fingerprint128::ZERO,
        });
        let opt_form = TypeNodeId(b.types.len() as u32);
        b.types.push(TypeNodeEntry {
            kind: unary_kind,
            form: TypeNode::Nominal { declaration: opt_decl.clone() },
            structural_fingerprint: Fingerprint128::ZERO,
        });

        let pair_int_str = b.add_type(TypeNode::Applied {
            origin: pair_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t), StaticArgumentRef::Term(str_t)]),
        });
        let pair_str_str = b.add_type(TypeNode::Applied {
            origin: pair_form,
            arguments: Box::new([StaticArgumentRef::Term(str_t), StaticArgumentRef::Term(str_t)]),
        });
        let pair_int_dyn = b.add_type(TypeNode::Applied {
            origin: pair_form,
            arguments: Box::new([StaticArgumentRef::Term(int_t), StaticArgumentRef::DynamicType]),
        });

        // Generic parameter T for structural & exact-case template instantiation tests.
        let param_t = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(opt_decl.clone()),
            index: 0,
        };
        let param_t_node = b.add_type(TypeNode::Parameter(param_t.clone()));
        let open_tuple_t = b.add_type(TypeNode::OpenTuple(OpenTupleTypeRef {
            elements: Box::new([TupleElementRef {
                label: None,
                ty: param_t_node,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            positional_remainder: AnonymousTupleRemainderRef::Unconstrained,
            labeled_remainder: AnonymousTupleRemainderRef::None,
        }));
        let open_record_t = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
                ty: param_t_node,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            remainder: AnonymousRecordRemainderRef::Unconstrained,
        }));
        let keyed_record_t = b.add_type(TypeNode::AnonymousRecord(AnonymousRecordTypeRef {
            fields: Box::new([RecordFieldRef {
                key: telos_type_meta::type_node::FieldKeyRef::Symbol("x".into()),
                ty: param_t_node,
                presence: StructuralMemberPresenceRef::Required,
            }]),
            remainder: AnonymousRecordRemainderRef::KeyedTyped {
                key_type: str_t,
                value_type: param_t_node,
            },
        }));
        let opt_of_t = b.add_type(TypeNode::Applied {
            origin: opt_form,
            arguments: Box::new([StaticArgumentRef::Term(param_t_node)]),
        });
        let exact_case_t = b.add_type(TypeNode::ExactCase {
            variant: StableVariantRef {
                owner: opt_decl.clone(),
                selector: "Some(_)".into(),
            },
            enum_type: opt_of_t,
        });
        let pair_sig = b.add_invariant_signature(&pair_decl, &["A", "B"]);
        let _opt_sig = b.add_invariant_signature(&opt_decl, &["T"]);
        b.declarations.push(DeclarationTypeRecord {
            declaration: pair_decl,
            form: pair_form,
            kind: binary_kind,
            generic_signature: Some(pair_sig),
            superclass_template: None,
            instance_callables: Box::new([]),
            class_callables: Box::new([]),
            instance_fields: Box::new([]),
            class_fields: Box::new([]),
            flags: DeclarationTypeFlags::default(),
            algebraic: None,
            source: None,
        });

        let pool = b.register_into(&mut vm);
        let base = |node| RuntimeTypeRef::Base { pool, node };

        // Mixed wildcard application Pair<Int, Dynamic>:
        let inst_int_str = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(pair_class, 0))));
        vm.retain_value_runtime_type(inst_int_str, base(pair_int_str));
        let inst_str_str = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(pair_class, 0))));
        vm.retain_value_runtime_type(inst_str_str, base(pair_str_str));
        let erased_pair = Value::obj(vm.heap.alloc(Object::Instance(crate::heap::InstanceObject::new(pair_class, 0))));

        assert_eq!(
            reflected_value_membership(&mut vm, inst_int_str, base(pair_int_dyn)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, inst_str_str, base(pair_int_dyn)),
            ReflectedMembership::NotMember
        );
        assert_eq!(
            reflected_value_membership(&mut vm, erased_pair, base(pair_int_dyn)),
            ReflectedMembership::Unavailable
        );

        // Generic instantiation of OpenTuple, AnonymousRecord, and ExactCase (T = Int):
        let env = RuntimeTypeEnvironment::new(vec![(param_t, base(int_t))]);
        let instantiated_open_tuple = instantiate_reified_type_recipe(
            RuntimeTypeRecipe::Template(base(open_tuple_t)),
            &env,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .expect("OpenTuple instantiates with T = Int");
        assert!(certify_total_target(&vm, instantiated_open_tuple, 0, &mut HashSet::new()).unwrap());
        let good_tup = make_tuple(&mut vm, vec![(None, Value::int(1)), (None, Value::int(2))]);
        let no = vm.alloc_string_value("no".into());
        let bad_tup = make_tuple(&mut vm, vec![(None, no)]);
        assert_eq!(
            reflected_value_membership(&mut vm, good_tup, instantiated_open_tuple),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership(&mut vm, bad_tup, instantiated_open_tuple),
            ReflectedMembership::NotMember
        );

        let instantiated_open_record = instantiate_reified_type_recipe(
            RuntimeTypeRecipe::Template(base(open_record_t)),
            &env,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .expect("AnonymousRecord instantiates with T = Int");
        assert!(certify_total_target(&vm, instantiated_open_record, 0, &mut HashSet::new()).unwrap());
        let instantiated_keyed_record = instantiate_reified_type_recipe(
            RuntimeTypeRecipe::Template(base(keyed_record_t)),
            &env,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .expect("keyed remainder instantiates with T = Int");
        assert!(certify_total_target(&vm, instantiated_keyed_record, 0, &mut HashSet::new()).unwrap());

        let valid = make_record(
            &mut vm,
            vec![(FieldKey::symbol("x"), Value::int(1)), (FieldKey::string("extra"), Value::int(2))],
        );
        let bad_key = make_record(
            &mut vm,
            vec![(FieldKey::symbol("x"), Value::int(1)), (FieldKey::symbol("extra"), Value::int(2))],
        );
        let bad_extra = make_record(&mut vm, vec![(FieldKey::symbol("x"), Value::int(1)), (FieldKey::string("extra"), no)]);
        let bad_fixed = make_record(&mut vm, vec![(FieldKey::symbol("x"), no)]);
        let missing_fixed = make_record(&mut vm, vec![(FieldKey::string("extra"), Value::int(2))]);
        for (record, open_expected, keyed_expected) in [
            (valid, ReflectedMembership::Member, ReflectedMembership::Member),
            (bad_key, ReflectedMembership::Member, ReflectedMembership::NotMember),
            (bad_extra, ReflectedMembership::Member, ReflectedMembership::NotMember),
            (bad_fixed, ReflectedMembership::NotMember, ReflectedMembership::NotMember),
            (missing_fixed, ReflectedMembership::NotMember, ReflectedMembership::NotMember),
        ] {
            assert_eq!(reflected_value_membership(&mut vm, record, instantiated_open_record), open_expected);
            assert_eq!(reflected_value_membership(&mut vm, record, instantiated_keyed_record), keyed_expected);
        }

        let instantiated_exact_case = instantiate_reified_type_recipe(
            RuntimeTypeRecipe::Template(base(exact_case_t)),
            &env,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .expect("ExactCase instantiates with T = Int");
        assert!(matches!(
            instantiated_exact_case,
            RuntimeTypeRef::Overlay(id)
                if matches!(vm.runtime_typing_context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::ExactCase { .. }))
        ));
    }
}
