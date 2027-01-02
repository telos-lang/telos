use crate::heap::ArrayLiteralBuilderObject;
use crate::heap::ArrayObject;
use crate::heap::BagObject;
use crate::heap::BijectionObject;
use crate::heap::BlockObject;
use crate::heap::BufferObject;
use crate::heap::BytesObject;
use crate::heap::ClassObject;
use crate::heap::ClosureObject;
use crate::heap::IndexedDictObject;
use crate::heap::InstanceObject;
use crate::heap::KeyedIterObject;
use crate::heap::ListObject;
use crate::heap::MapObject;
use crate::heap::MetadataTupleObject;
use crate::heap::ModuleObject;
use crate::heap::MutableBagObject;
use crate::heap::OrderedSetObject;
use crate::heap::PersistentHashNode;
use crate::heap::PersistentKeyedObject;
use crate::heap::RangeObject;
use crate::heap::RecordObject;
use crate::heap::SliceObject;
use crate::heap::StringObject;
use crate::heap::TupleObject;
use crate::heap::TupleSliceObject;
use crate::heap::Upvalue;
use crate::interner::Symbol;
use crate::method::MethodObject;
use crate::value::Value;
use indexmap::IndexMap;
use std::sync::Arc;
use telos_semantic::types::family::FamilyOperationShape;

use super::ArgumentPackBuilderObject;
use super::reflection::{ChildModuleTableObject, ExportTableObject, ModuleIdentityObject, PackageIdentityObject, ProjectIdentityObject, ProjectObject};
use super::{ClassId, FiberObject, ObjRef, RecordLiteralBuilderObject};

/// The tagged payload stored at each live [`ObjRef`] in the [`super::Heap`].
///
/// Every heap-allocated Telos object is one of these variants. Immediate
/// values (`nil`, booleans, numbers, interned symbols) are *not* here — they
/// live inline in [`crate::value::Value`] per
/// [ADR-0010](../../../docs/adr/accepted/0010-tagged-value-enum.md).
pub enum Object {
    /// A user-defined object with per-instance fields ([`InstanceObject`]).
    Instance(InstanceObject),
    /// A class or metaclass row in the tower ([`ClassObject`]).
    ///
    /// **Boxed.** `ClassObject` is the fattest payload (280 B measured); the
    /// `SlotMap` sizes every slot to the fattest variant, so leaving it inline
    /// would tax every `Str`/`Tuple`/`Instance` on the hot `Heap::get` path. See
    /// [memory-management.md §7](../../../docs/spec/v0.2/memory-management.md).
    Class(Box<ClassObject>),
    /// A method — primitive or bytecode closure ([`MethodObject`]).
    ///
    /// **Boxed** (88 B) — see [`Object::Class`].
    Method(Box<MethodObject>),
    /// A loaded module and its global slots ([`ModuleObject`]).
    ///
    /// **Boxed** (168 B) — see [`Object::Class`].
    Module(Box<ModuleObject>),
    /// A compiled closure over a [`crate::callable::Callable`] ([`ClosureObject`]).
    ///
    /// **Boxed** (160 B) — see [`Object::Class`].
    Closure(Box<ClosureObject>),
    /// An immutable interned-by-content string ([`StringObject`]).
    Str(StringObject),
    /// Transitional home-frame wrapper for a first-class closure.
    ///
    /// This internal representation surfaces as `Closure`; Task Set 4 removes
    /// the wrapper while preserving non-local-return bookkeeping.
    Block(BlockObject),
    /// A method closed over a receiver — the result of `Method#bind(_)`.
    /// Its surface class is `BoundMethod`; it responds to the `Function` call
    /// protocol by delegating to [`crate::vm::VM::invoke_method_object`]
    /// (U-CORE-3, [ADR-0028](../../../docs/adr/accepted/0028-amend-floor-admit-method-reflection.md)).
    /// **Boxed** (48 B) — see [`Object::Class`].
    BoundMethod(Box<BoundMethodObject>),
    /// A heap-allocated upvalue cell ([`Upvalue`]).
    Upvalue(Upvalue),
    /// A native array-backed list ([`ListObject`],
    /// [ADR-0020](../../../docs/adr/accepted/0020-kernel-list-native-array-protocol.md)).
    List(ListObject),
    /// A native fixed-extent array ([`ArrayObject`]).
    Array(ArrayObject),
    /// An intrinsically immutable dimensioned sequence.
    Vector(super::VectorObject),
    /// Native owned bounded storage with an initialized prefix.
    Buffer(BufferObject),
    /// Bounded builder without public Buffer positional aliases.
    BoundedStorage(BufferObject),
    /// Runtime-sized immutable storage, distinct from Vector<T,N>.
    FrozenStorage(super::VectorObject),
    /// Read-only view retaining its Array, Vector, or Buffer owner.
    Slice(SliceObject),
    /// A compiler-owned dynamic Array literal builder. Boxed to preserve arena slot size.
    ArrayLiteralBuilder(Box<ArrayLiteralBuilderObject>),
    /// A cooperative fiber — the sole concurrency primitive
    /// ([`FiberObject`], [ADR-0030](../../../docs/adr/accepted/0030-fibers-and-futures-cooperative-concurrency.md) §2).
    ///
    /// Reached through [`Value::obj`](crate::value::Value::obj) exactly as a
    /// [`Object::List`] is — there is **no** `Value::Fiber` arm (ADR-0030 §2,
    /// forward-compat §7 D2). It owns its own value + call stacks so it can be
    /// suspended and resumed by an O(1) pointer swap of `vm.current`.
    ///
    /// **Boxed** (176 B) — see [`Object::Class`].
    Fiber(Box<FiberObject>),
    /// A native, insertion-ordered hash map ([`MapObject`],
    /// [ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// Keyed by **Telos** `hash`+`==` (not Rust identity) — see
    /// the `heap::map` module doc. Mutable ⇒ inherits identity `Object#hash`, not a valid
    /// `Map`/`Set` key (Q5, collection-protocol law 4).
    ///
    /// **Boxed** (72 B) — see [`Object::Class`].
    MutMap(Box<MapObject>),
    /// A mutable keys-only hash set — a [`MapObject`] whose `.1` (value) slot
    /// is always [`crate::value::NIL`] and unread by `MutSet`'s `.telos`
    /// protocol. It shares [`MapObject`]'s backing struct with [`Object::MutMap`]
    /// and is a distinct heap variant, so `aMutSet.class == MutSet`.
    ///
    /// **Boxed** (72 B) — see [`Object::Class`].
    MutSet(Box<MapObject>),
    /// A persistent immutable hash set: a [`PersistentKeyedObject`] whose entries
    /// carry no value. Every update returns a new set and leaves older roots intact.
    ///
    /// **Boxed** — see [`Object::Class`].
    Set(Box<PersistentKeyedObject>),
    /// A persistent immutable hash map: a [`PersistentKeyedObject`] whose entries
    /// carry a mapped value. Every update returns a new map and leaves older roots intact.
    ///
    /// **Boxed** — see [`Object::Class`].
    Map(Box<PersistentKeyedObject>),
    /// Native encounter-order cursor over a persistent [`Object::Set`].
    ///
    /// **Boxed** — see [`Object::Class`].
    SetIter(Box<KeyedIterObject>),
    /// Native encounter-order cursor over a persistent [`Object::Map`].
    ///
    /// **Boxed** — see [`Object::Class`].
    MapIter(Box<KeyedIterObject>),
    /// A mutable exact-multiplicity collection with ordered distinct members.
    /// Boxed to keep the shared arena slot size stable.
    MutableBag(Box<MutableBagObject>),
    /// An insertion-ordered map with explicit positional operations.
    IndexedDict(Box<IndexedDictObject>),
    /// A mutable unique collection whose encounter order participates in equality.
    OrderedSet(Box<OrderedSetObject>),
    /// A private immutable node in a persistent hash trie. Boxed to keep arena slot size stable.
    PersistentHashNode(Box<PersistentHashNode>),
    /// A persistent immutable multiset with exact counts and HAMT backing. Boxed to keep arena slot size stable.
    Bag(Box<BagObject>),
    /// A persistent bidirectional map backed by dual persistent hash tries. Boxed to keep arena slot size stable.
    Bijection(Box<BijectionObject>),
    /// A native, fixed-length, mutable octet buffer ([`BytesObject`],
    /// [PDR-0011](../../../docs/decisions/0011-admit-bytes-native-octet-buffer.md)).
    /// `Tuple`'s backing shape (`Box<[u8]>`, length fixed at construction)
    /// with `List`'s mutability corner: contents mutable ⇒ identity
    /// `Object#hash`, not a valid `Map`/`Set` key (collection-protocol
    /// law 4). Reached through [`Value::obj`](crate::value::Value::obj); there is **no** `Value::Bytes`
    /// arm (ADR-0010 minimalism). Holds no [`Value`]s, so the tracer has
    /// nothing to visit, and its drop glue frees plain memory only — no OS
    /// handle lives here, so PDR-0005 §4's back-door-finalizer hazard does
    /// not apply to this arm.
    Bytes(BytesObject),
    /// A native, fixed-arity immutable product ([`TupleObject`],
    /// [ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// Immutable ⇒ value-hashable and a valid `Map`/`Set` key (Q5,
    /// collection-protocol law 4) — the opposite corner of the mutability
    /// axis from [`Object::List`]/[`Object::MutMap`]/[`Object::MutSet`].
    Tuple(TupleObject),
    /// An immutable O(1) root-relative slice view over a [`TupleObject`].
    TupleSlice(TupleSliceObject),
    /// An immutable lazy `Tuple` over a committed metadata descriptor sequence.
    MetadataTuple(MetadataTupleObject),
    /// A native immutable labeled product. Boxed to preserve arena slot size.
    Record(Box<RecordObject>),
    /// A native range bounds descriptor ([`RangeObject`],
    /// [ADR-0032](../../../docs/adr/accepted/0032-collections-representation-and-literals.md) §1,
    /// [ADR-0039](../../../docs/adr/accepted/0039-amend-floor-admit-collection-container-primitives.md)).
    /// Omitted endpoints use the private `Value::Nil` sentinel, preserving the
    /// compact two-Value-plus-flag layout. Progression and equality semantics
    /// are deferred.
    Range(RangeObject),
    /// A bound `&` callable reference — the callable **Family** value
    /// produced by `&obj.name` ([`FamilyObject`], selectors.md §3, [ADR-0047]).
    ///
    /// Bound forms only in this unit: `receiver` is always a concrete bound
    /// value. The spec is either an exact interned selector or an immutable
    /// selector-pattern object.
    ///
    /// [ADR-0047]: ../../../docs/adr/accepted/0047-amend-floor-admit-family-call-router.md
    Family(Box<FamilyObject>),
    /// An unbound `&Type#selector` callable reference awaiting a receiver
    /// (`UnboundFamily<-S, +P>`, `typed-callables.md` §4). Boxed to preserve
    /// arena slot size.
    UnboundFamily(Box<UnboundFamilyObject>),
    /// An immutable structural selector pattern compiled from a first-class
    /// selector-spec literal. It is boxed so selector metadata does not grow
    /// every arena slot.
    SelectorPattern(Box<SelectorPatternObject>),
    /// An immutable snapshot of the effective methods selected by a structural
    /// selector pattern. The pattern and captured method handles are retained so
    /// later method replacement cannot change this value's routing.
    MethodFamily(Box<MethodFamilyObject>),
    /// A captured `MethodFamily` closed over a receiver. It selects only from
    /// the immutable snapshot and never performs live receiver lookup.
    BoundMethodFamily(BoundMethodFamilyObject),
    /// An arbitrary-precision integer ([`num_bigint::BigInt`]).
    /// Normalization guarantees this is never representable as `i64`.
    LargeInt(num_bigint::BigInt),
    /// Private compiler/VM-only outgoing argument assembly state.
    PackBuilder(Box<ArgumentPackBuilderObject>),
    /// Private compiler/VM-only dynamic Record literal assembly state.
    RecordLiteralBuilder(Box<RecordLiteralBuilderObject>),
    /// A project development environment ([`ProjectObject`]).
    Project(Box<ProjectObject>),
    /// Reflective public export table ([`ExportTableObject`]).
    ExportTable(Box<ExportTableObject>),
    /// Exposed child module table ([`ChildModuleTableObject`]).
    ChildModuleTable(Box<ChildModuleTableObject>),
    /// Opaque module identity ([`ModuleIdentityObject`]).
    ModuleIdentity(Box<ModuleIdentityObject>),
    /// Opaque package artifact identity ([`PackageIdentityObject`]).
    PackageIdentity(Box<PackageIdentityObject>),
    /// Opaque project identity ([`ProjectIdentityObject`]).
    ProjectIdentity(Box<ProjectIdentityObject>),
    /// Boxed typing context or descriptor object ([`super::typing::TypingObject`]).
    Typing(Box<super::typing::TypingObject>),
    /// Route-reflection view, executable route or method table ([`super::route_reflection::RouteReflectionObject`]).
    RouteReflection(Box<super::route_reflection::RouteReflectionObject>),
    /// Opaque typed invocation or escaped continuation with GC-owned captures.
    Interception(Box<super::interception::InterceptionObject>),
    /// A VM-issued frame for one frozen implementation-stage activation.
    AttributeInvocation(Box<crate::vm::attribute::AttributeInvocationObject>),
    /// A compiler-issued handle to one attribute-owned hidden layout slot.
    AttributeLayoutSlot(Box<crate::vm::attribute::AttributeLayoutSlotObject>),
    /// VM-issued authority to access one represented physical storage location.
    StorageCell(Box<super::StorageCellObject>),
    /// Opaque carrier owned by a diagnostic view. Never part of an executable image.
    Raised(std::sync::Arc<crate::error::DiagnosticOccurrence>),
    /// ADT case object with immutable payload values.
    AdtCase(Box<super::adt::AdtCaseObject>),
    /// Heap-boxed `Option::Some` retaining an exact per-layer specialization
    /// when nested `Some` wrappers carry distinct or widened specializations.
    OptionSome(OptionSomeObject),
    /// Materialized positive-arity data instance.
    Data(Box<super::data::DataObject>),
    /// Reified first-class associated family capability object.
    AssociatedFamily(Box<super::associated::AssociatedFamilyObject>),
    /// A VM-private carrier for an existential value.
    Existential(Box<ExistentialCarrierObject>),
    /// Native VM-backed `DebugFormatter`.
    DebugFormatter(Box<super::debug_format::DebugFormatterObject>),
    /// Native VM-backed structured debug builder (`DebugStruct`/`Tuple`/`List`/`Map`/`Set`).
    DebugBuilder(Box<super::debug_format::DebugBuilderObject>),
}

const _: () = assert!(std::mem::size_of::<TupleObject>() == 32);
const _: () = assert!(std::mem::size_of::<TupleSliceObject>() == 24);
const _: () = assert!(std::mem::size_of::<MetadataTupleObject>() == 16);
const _: () = assert!(std::mem::size_of::<Object>() <= 48);

/// A bound `&` callable reference (selectors.md §3).
///
/// Reached through [`Value::obj`](crate::value::Value::obj) exactly as an [`Object::List`] is — there
/// is no `Value::Family` arm (`Value` stays minimal, ADR-0010). The object is
/// immutable once constructed, while its conditional dispatch table is shared
/// through an atomically reference-counted slice.
#[derive(Debug, Clone)]
pub struct FamilyObject {
    /// The receiver this family is bound to — `obj` in `&obj.name`, or the
    /// class object itself in `&Type.name`.
    pub receiver: Value,
    /// Exact selectors remain compact interned symbols; patterns are heap
    /// objects so their structural predicate can be shared by all calls.
    pub spec: FamilySpec,
    /// Additional closed selector-domain restriction. The original spec and
    /// acquired witness inventory remain routing evidence, not the effective
    /// authority of a restricted value.
    pub(crate) restricted_scope: Option<Arc<telos_common::selector::SelectorScope>>,
    /// Authority checked at acquisition for an exact selector.
    pub(crate) exact_authority: Option<ExactFamilyAuthority>,
    /// Closed pattern inventory and its acquiring viewer.
    pub(crate) pattern_authority: Option<PatternFamilyAuthority>,
    /// Canonical conditional selections retained by semantic lowering. Each
    /// entry carries only its selected fallback and declaring runtime owner;
    /// it is not a generic-argument or impl-domain table.
    pub conditional: Arc<[ConditionalFamilyDispatchEntry]>,
    /// Canonical trait-dispatch evidence for a trait-derived exact Family.
    /// Retains the proven invocation spec and acquiring caller environments so
    /// each activation resolves the target and trait evidence live in the
    /// current dispatch world without freezing a `Method`.
    pub(crate) trait_dispatch: Option<Arc<TraitFamilyDispatch>>,
}

/// Live unbound selector-family capability awaiting a receiver (`&Type#sel`).
/// Retains the acquired selector domain, dispatch side, viewer authority, and
/// any conditional or trait-dispatch evidence without capturing a receiver or
/// freezing a `Method`.
#[derive(Debug, Clone)]
pub struct UnboundFamilyObject {
    pub spec: FamilySpec,
    /// Whether acquisition was checked against a contextual callable type.
    pub(crate) callable: bool,
    pub side: telos_semantic::identity::DispatchSide,
    pub(crate) exact_authority: Option<ExactFamilyAuthority>,
    pub(crate) pattern_authority: Option<UnboundPatternFamilyAuthority>,
    pub conditional: Arc<[ConditionalFamilyDispatchEntry]>,
    pub(crate) trait_dispatch: Option<Arc<TraitFamilyDispatch>>,
}

/// Retained pattern inventory and viewer authority for an `UnboundFamily`.
/// Binding to a receiver materializes a live `PatternFamilyPublicationLease`
/// anchored on that receiver's runtime class.
#[derive(Debug, Clone)]
pub(crate) struct UnboundPatternFamilyAuthority {
    pub pattern: telos_common::selector::SelectorPattern,
    pub members: Arc<[crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember]>,
    pub trait_dispatch: Box<[(u16, TraitFamilyDispatch)]>,
    pub access: Option<ClassId>,
    pub origin: crate::method::RuntimeAccessOrigin,
}

/// Runtime execution payload for one semantically selected trait-derived exact
/// `Family`. Retains the authenticated trait invocation spec plus the acquiring
/// frame's type/conformance environments so escaped generic or derived evidence
/// survives frame return while method and requirement resolution remains live.
#[derive(Debug, Clone)]
pub(crate) struct TraitFamilyDispatchEntry {
    pub invocation: Arc<crate::chunk::ExecutableTraitInvocationSpec>,
    pub caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
    pub caller_conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
}

/// Exact or pattern-member Family trait evidence. Assumed and existential
/// acquisitions retain provenance/view identity, never a frozen method.
///
/// Assumed acquisition retains the caller environments because generic evidence
/// may outlive the acquiring frame. Those environments are template/evidence
/// authority only: caller-relative Self is stripped before activating the live
/// Family on its current receiver.
#[derive(Debug, Clone)]
pub(crate) enum TraitFamilyDispatch {
    Selected(TraitFamilyDispatchEntry),
    Assumed {
        requirement: telos_semantic::traits::TraitRequirementId,
        slot: u16,
        caller_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        caller_conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    },
    Existential(Arc<crate::modules::semantic_lowering::ExistentialRequirementInvocationSpec>),
}

/// A bounded live-operation grant, not a retained implementation.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExactFamilyAuthority {
    pub selector: Symbol,
    pub access: Option<ClassId>,
    pub origin: crate::method::RuntimeAccessOrigin,
}

#[derive(Debug, Clone)]
pub(crate) struct PatternFamilyAuthority {
    pub lease: Arc<PatternFamilyPublicationLease>,
    pub access: Option<ClassId>,
    pub origin: crate::method::RuntimeAccessOrigin,
}

/// A live Family retains a contract dependency, not an old Method or world.
#[derive(Debug)]
pub(crate) struct PatternFamilyPublicationLease {
    pub target_class: ClassId,
    pub pattern: telos_common::selector::SelectorPattern,
    pub members: Arc<[crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember]>,
    pub trait_dispatch: Box<[(u16, TraitFamilyDispatch)]>,
    /// Only selectors still admitted by the restricted capability retain
    /// world-publication dependencies. None is the original acquisition.
    pub restricted_scope: Option<Arc<telos_common::selector::SelectorScope>>,
}

#[derive(Debug, Clone, Copy)]
pub enum FamilySpec {
    Exact(Symbol),
    Pattern(ObjRef),
}

/// Runtime execution payload for one semantically selected conditional family
/// member. The VM uses the declaring class only to preserve ordinary subclass
/// override behavior; applicability was already proven by semantic analysis.
#[derive(Debug, Clone)]
pub struct ConditionalFamilyDispatchEntry {
    pub operation: FamilyOperationShape,
    pub selector: Symbol,
    pub declaring_class: ClassId,
    pub fallback_method: ObjRef,
    pub type_environment: crate::typing::RuntimeTypeEnvironmentId,
    pub conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
}

pub use super::selector_pattern::SelectorPatternObject;

/// The immutable result of extracting a structural selector pattern from a
/// behavior. Exact bindings preserve declaration/inheritance order; rest
/// candidates preserve subclass-to-superclass fallback order.
#[derive(Debug, Clone)]
pub struct MethodFamilyObject {
    /// Behavior whose effective method dictionaries were scanned at capture.
    pub source_behavior: ClassId,
    /// Immutable selector-pattern object used to define the snapshot.
    pub pattern: ObjRef,
    /// Exact, non-rest bindings keyed by canonical selector in capture order.
    /// Route bindings retain their capture-time arm arrays.
    pub exact_methods: IndexMap<Symbol, crate::method::FrozenMethodBinding>,
    /// Rest bindings in subclass-to-superclass precedence order. Route heads
    /// retain their capture-time arm arrays rather than consulting live state.
    pub rest_candidates: Box<[crate::method::FrozenMethodBinding]>,
}

/// A captured method-family snapshot closed over an explicit receiver.
#[derive(Debug, Clone, Copy)]
pub struct BoundMethodFamilyObject {
    /// Immutable MethodFamily snapshot handle.
    pub family: ObjRef,
    /// Receiver supplied by `MethodFamily#bind(_)`.
    pub receiver: Value,
}

/// The payload of an [`Object::BoundMethod`] — a reified [`MethodObject`]
/// closed over an explicit receiver, the runtime value
/// [`crate::primitive::method::method_bind`] (`Method#bind(_)`, U-CORE-3)
/// constructs.
///
/// Unlike [`BlockObject`], a `BoundMethodObject` carries no closure or
/// home-frame token: it must work for **primitive** methods too (which have
/// no [`ClosureObject`]), and it is not itself a lexical block, so it has no
/// non-local return and introduces no frame-indexing
/// ([ADR-0028](../../../docs/adr/accepted/0028-amend-floor-admit-method-reflection.md)
/// forward-compat §1). Calling it (`bound.call(args)`) and
/// `method.invokeOn(receiver, args)` funnel through the same
/// [`crate::vm::VM::invoke_method_object`] workhorse, so the two are
/// identical by construction (R-INV-3.3).
#[derive(Debug, Clone)]
pub struct BoundMethodObject {
    /// The wrapped [`Object::Method`] handle (or route head).
    pub method: ObjRef,
    /// Capture-time route arm snapshot when `method` is a typed-route head, so
    /// later in-place route-head mutations cannot alter this bound method.
    pub route_arms: Option<std::sync::Arc<[Option<ObjRef>]>>,
    /// The receiver this method is closed over.
    pub receiver: Value,
    /// Captured exact trait evidence for a trait-bound reference. Ordinary
    /// method bindings use `EMPTY` and retain their existing behavior.
    pub conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
}

impl BoundMethodObject {
    /// Constructs a bound method retaining the full frozen binding (`Direct` or
    /// `Route` arm snapshot).
    pub fn from_binding(
        binding: &crate::method::FrozenMethodBinding,
        receiver: Value,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> Self {
        Self {
            method: binding.head(),
            route_arms: binding.route_arms().map(std::sync::Arc::from),
            receiver,
            conformance_environment,
        }
    }

    /// Reconstructs the frozen binding retained by this bound method.
    pub fn world_binding(&self) -> crate::method::FrozenMethodBinding {
        match &self.route_arms {
            Some(arms) => crate::method::FrozenMethodBinding::Route {
                head: self.method,
                arms: std::sync::Arc::clone(arms),
                plan: crate::method::RoutePlanState::Pending,
            },
            None => crate::method::FrozenMethodBinding::Direct(self.method),
        }
    }
}

/// VM-private carrier for an existential value.
#[derive(Debug, Clone, PartialEq)]
pub struct ExistentialCarrierObject {
    pub underlying: Value,
    pub evidence: crate::typing::conformance_environment::RuntimeExistentialEvidenceId,
}

/// Heap-allocated `Option::Some` wrapper used when nested `Some` values need
/// to preserve independent per-layer specializations without overwriting the
/// compressed immediate specialization slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OptionSomeObject {
    pub payload: Value,
    pub specialization: Option<crate::adt::RuntimeSumSpecializationId>,
}
