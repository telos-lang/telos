//! Bounded runtime typing overlay for dynamically constructed types and kinds.

use crate::heap::ClassId;
use crate::typing::handle::{RuntimeOverlayKindId, RuntimeOverlayTypeId, RuntimeTypeRef};
use std::collections::HashMap;
use telos_semantic::field_key::FieldKey;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeOverlayKindNode {
    Type,
    Arrow {
        parameters: Box<[crate::typing::handle::RuntimeKindRef]>,
        result: Box<crate::typing::handle::RuntimeKindRef>,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeOverlayTypeNode {
    Nominal {
        class: ClassId,
    },
    /// Runtime-only exact case evidence for receiver specialization. The
    /// enclosing application retains generic arguments; the stable variant
    /// identity is never inferred from a selected method's owner.
    ExactCase {
        variant: telos_type_meta::identity::StableVariantRef,
        enum_type: RuntimeTypeRef,
    },
    Applied {
        origin: RuntimeTypeRef,
        arguments: Box<[RuntimeStaticArgument]>,
    },
    Union(Box<[RuntimeTypeRef]>),
    /// Canonical proper-type intersection constructed by compiler-owned TypeForm operations.
    Intersection(Box<[RuntimeTypeRef]>),
    Tuple(Box<[RuntimeTupleElement]>),
    /// Ground open tuple with fixed elements and optional positional/labeled remainders.
    OpenTuple {
        elements: Box<[RuntimeTupleElement]>,
        positional_remainder: RuntimePackRemainder,
        labeled_remainder: RuntimePackRemainder,
    },
    /// Closed argument pack proper type with positional order and canonical labeled entries.
    Pack(Box<[RuntimeTupleElement]>),
    /// Exact positional type-pack term (kind `TypePack`), distinct from the
    /// proper value type `Pack<...>`.
    TypePack(Box<[RuntimeTypeRef]>),
    /// Exact labeled type-pack term (kind `LabeledTypePack`).
    LabeledTypePack(Box<[RuntimeLabeledTypePackElement]>),
    /// Exact two-lane type-pack product (kind `CompleteTypePack`).
    CompleteTypePack {
        positionals: RuntimeTypeRef,
        labeled: RuntimeTypeRef,
    },
    /// Ground open argument Pack. Fixed elements retain selector order while
    /// typed remainders carry their substituted runtime element contracts.
    OpenPack {
        elements: Box<[RuntimeTupleElement]>,
        positional_remainder: RuntimePackRemainder,
        labeled_remainder: RuntimePackRemainder,
    },
    Record(Box<[RuntimeRecordField]>),
    /// Ground open record with fixed required fields and an anonymous remainder.
    AnonymousRecord {
        fields: Box<[RuntimeRecordField]>,
        remainder: RuntimeRecordRemainder,
    },
    Callable {
        parameters: Box<[RuntimeCallableParameter]>,
        return_type: RuntimeTypeRef,
    },
    TypeLambda {
        parameters: Box<[RuntimeOverlayTypeParameter]>,
        body: RuntimeTypeRef,
    },
    Special(Box<str>),
    SelfType(Option<ClassId>),
    /// Ground `CallKey<S, Sel, G, A>` built only by typed interception.
    /// Runtime-only: it never enters portable artifacts.
    CallKey(Box<RuntimeCallKey>),
    /// Behavioral surface `T::Surface` of a runtime type `T`.
    /// Idempotent (`SurfaceOf(SurfaceOf(T)) == SurfaceOf(T)`) and runtime-only.
    SurfaceOf(RuntimeTypeRef),
    /// Structural behavioral surface `protocol { ... }` instantiated at runtime.
    Surface(RuntimeSurfaceRow),
    /// De Bruijn index referencing an enclosing recursive structural surface.
    SurfaceSelf(u32),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeSurfaceRouteArm {
    pub signature: RuntimeTypeRef,
    pub is_final: bool,
    pub routable: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeSurfaceEntry {
    pub selector: Box<str>,
    pub optional: bool,
    pub arms: Box<[RuntimeSurfaceRouteArm]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeSurfaceRestEntry {
    pub domain: telos_common::selector::SurfaceRestDomain,
    pub optional: bool,
    pub arms: Box<[RuntimeSurfaceRouteArm]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeSurfaceRow {
    pub is_recursive: bool,
    pub entries: Box<[RuntimeSurfaceEntry]>,
    pub rest_entries: Box<[RuntimeSurfaceRestEntry]>,
    pub closed: bool,
}

/// Argument pack carried by a runtime call key.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimePackRemainder {
    None,
    Unconstrained,
    Typed(RuntimeTypeRef),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeCallKeyPack {
    /// The initiating caller's static complete pack `A` (a `Site` key).
    Caller(RuntimeTypeRef),
    /// Instantiated selected-arm lanes in physical selector order (an `Arm` key).
    Lanes(Box<[RuntimeTypeRef]>),
}

/// Distinct capability role carried by a runtime `RuntimeCallKey`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeCallEvidenceKind {
    /// Statically proven site (`Call<S> |= CallSite<S>`).
    ProvenCall,
    /// Checked boundary site (`CallSite<S>` only; never satisfies `Call<S>`).
    CheckedSite,
    /// Instantiated declared arm evidence (`ArmOf<S> |= CallSite<S>`).
    DeclaredArm,
    /// Selected arm evidence delivered to handler (`Intercepted<S> |= ArmOf<S> |= CallSite<S>`).
    InterceptedArm,
}

/// One ground application of surface `S` at an exact selector, fixed `G` and
/// pack `A` (CALL-KEY-UNIQUE). `result` is derived from that tuple.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeCallKey {
    /// Surface `S`.
    pub surface: RuntimeTypeRef,
    /// Exact call selector `Sel` (CALL-SELECTOR-EXACT).
    pub selector: crate::interner::Symbol,
    /// Fixed generic arguments `G`.
    pub generics: Box<[RuntimeTypeRef]>,
    /// Argument pack `A`.
    pub pack: RuntimeCallKeyPack,
    /// `ResultFor<S, Sel, G, A>`.
    pub result: RuntimeTypeRef,
    /// Evidence role distinguishing Call, CallSite, ArmOf, and Intercepted.
    pub kind: RuntimeCallEvidenceKind,
    /// `MappedArmOf<S, FA, FR>::Source` of an exposed transformed arm: the
    /// source arm key its mapping derivation formed it from
    /// (XFORM-SOURCE-ARM). `None` for every key that is not an exposed arm.
    pub source: Option<RuntimeTypeRef>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeRecordField {
    pub key: FieldKey,
    pub ty: RuntimeTypeRef,
}

/// Anonymous remainder of an instantiated open runtime record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeRecordRemainder {
    Unconstrained {
        key_type: Option<RuntimeTypeRef>,
    },
    Typed {
        key_type: Option<RuntimeTypeRef>,
        value_type: RuntimeTypeRef,
    },
}

/// One closed or open record-row argument carried by an applied runtime type.
///
/// A row is not itself a type term: keeping it distinct prevents an applied
/// `RecordFields` argument from being confused with a proper structural record.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeRecordRow {
    pub fields: Box<[RuntimeRecordField]>,
    pub tail: Option<telos_type_meta::StableTypeParameterRef>,
}

/// Heterogeneous static argument retained by a runtime applied type.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeStaticArgument {
    Term(RuntimeTypeRef),
    RecordRow(RuntimeRecordRow),
    DynamicType,
    /// Deferred static-value generic parameter. Ground instantiation resolves
    /// this through the runtime environment's exact value-binding lane.
    ValueParameter(telos_type_meta::generic::StableTypeParameterRef),
    /// A static value of a metadata pool's value table, e.g. the `3` of `Vector<Float, 3>`.
    Value {
        pool: crate::typing::handle::MetadataPoolId,
        node: telos_type_meta::static_value::StaticValueNodeId,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeOverlayTypeParameter {
    pub name: Box<str>,
    pub kind: crate::typing::handle::RuntimeKindRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeTupleElement {
    pub label: Option<Box<str>>,
    pub ty: RuntimeTypeRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeLabeledTypePackElement {
    pub label: Box<str>,
    pub element: RuntimeTypeRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeCallableParameter {
    pub label: Option<Box<str>>,
    pub ty: RuntimeTypeRef,
    pub rest: bool,
    pub rest_mode: Option<telos_type_meta::declaration::RestModeRef>,
    pub rest_value: Option<telos_type_meta::declaration::RestValueKindRef>,
}

impl RuntimeCallableParameter {
    pub(crate) fn exact_rest_mode(&self) -> Option<telos_type_meta::declaration::RestModeRef> {
        use telos_type_meta::declaration::RestModeRef as R;
        match (self.rest, self.rest_mode) {
            (false, None) => Some(R::None),
            (true, Some(mode @ (R::Positional | R::Labeled | R::Complete))) => Some(mode),
            _ => None,
        }
    }
}

pub(crate) trait RuntimeTypeOverlaySink {
    fn type_ref(&mut self, node: RuntimeOverlayTypeNode) -> RuntimeTypeRef;
}

/// Exact ordered fixed topology. No sorting of Tuple labels.
pub(crate) fn ordered_tuple_labels_valid<'a>(labels: impl ExactSizeIterator<Item = Option<&'a str>>) -> bool {
    if u32::try_from(labels.len()).is_err() {
        return false;
    }
    let mut seen = std::collections::HashSet::new();
    for label in labels {
        match label {
            Some(label) if seen.insert(label) => {}
            Some(_) => return false,
            None if seen.is_empty() => {}
            None => return false,
        }
    }
    true
}

/// Local normalization applies to direct and transactional interners.
/// Base references require the checked context boundary (registry access).
fn canonicalize_type_node<'a>(
    node: &mut RuntimeOverlayTypeNode,
    mut lookup: impl FnMut(RuntimeOverlayTypeId) -> Option<&'a RuntimeOverlayTypeNode>,
) -> Option<()> {
    use RuntimeOverlayTypeNode as N;
    use RuntimePackRemainder as R;
    let (elements, positional, labeled) = match node {
        N::Pack(elements) | N::OpenPack { elements, .. } => {
            elements.sort_by(|left, right| left.label.cmp(&right.label));
            return Some(());
        }
        N::Tuple(elements) => (elements, R::None, R::None),
        N::OpenTuple {
            elements,
            positional_remainder,
            labeled_remainder,
        } => (elements, *positional_remainder, *labeled_remainder),
        _ => return Some(()),
    };
    if !ordered_tuple_labels_valid(elements.iter().map(|e| e.label.as_deref())) {
        return None;
    }
    let mut check = |ty| match ty {
        RuntimeTypeRef::Base { .. } => Some(false),
        RuntimeTypeRef::Overlay(id) => match lookup(id)? {
            N::TypePack(_) | N::LabeledTypePack(_) | N::CompleteTypePack { .. } | N::TypeLambda { .. } => None,
            N::Special(name) if name.as_ref() == "Never" => Some(true),
            _ => Some(false),
        },
    };
    for element in elements.iter() {
        check(element.ty)?;
    }
    let mut normalize = |tail| match tail {
        R::Typed(ty) => Some(if check(ty)? { R::None } else { R::Typed(ty) }),
        other => Some(other),
    };
    let positional = normalize(positional)?;
    let labeled = normalize(labeled)?;
    if positional == R::None && labeled == R::None {
        *node = if elements.is_empty() {
            N::Special("Unit".into())
        } else {
            N::Tuple(std::mem::take(elements))
        };
    } else if let N::OpenTuple {
        positional_remainder,
        labeled_remainder,
        ..
    } = node
    {
        *positional_remainder = positional;
        *labeled_remainder = labeled;
    }
    Some(())
}

/// Append-only transaction for type nodes produced by one runtime typing
/// operation. It borrows the installed overlay for deduplication but records
/// only newly-created nodes, avoiding a full overlay clone for rollback.
pub(crate) struct RuntimeTypingOverlayTypeTransaction<'a> {
    base: &'a RuntimeTypingOverlay,
    base_len: usize,
    types: Vec<RuntimeOverlayTypeNode>,
    interner: HashMap<RuntimeOverlayTypeNode, RuntimeOverlayTypeId>,
}

pub(crate) struct RuntimeTypingOverlayTypeDelta {
    base_len: usize,
    types: Vec<RuntimeOverlayTypeNode>,
}

impl RuntimeTypingOverlayTypeDelta {
    pub(crate) fn is_empty(&self) -> bool {
        self.types.is_empty()
    }
}

impl RuntimeTypeOverlaySink for RuntimeTypingOverlayTypeTransaction<'_> {
    fn type_ref(&mut self, mut node: RuntimeOverlayTypeNode) -> RuntimeTypeRef {
        canonicalize_type_node(&mut node, |id| {
            let index = id.0 as usize;
            if index < self.base_len {
                self.base.type_node(id)
            } else {
                self.types.get(index - self.base_len)
            }
        })
        .expect("invalid trusted runtime Tuple transaction");
        if let Some(&id) = self.base.type_interner.get(&node) {
            return RuntimeTypeRef::Overlay(id);
        }
        if let Some(&id) = self.interner.get(&node) {
            return RuntimeTypeRef::Overlay(id);
        }
        let id = RuntimeOverlayTypeId(
            u32::try_from(self.base_len.checked_add(self.types.len()).expect("runtime overlay capacity")).expect("runtime overlay capacity"),
        );
        self.types.push(node.clone());
        self.interner.insert(node, id);
        RuntimeTypeRef::Overlay(id)
    }
}

impl RuntimeTypingOverlayTypeTransaction<'_> {
    pub(crate) fn finish(self) -> RuntimeTypingOverlayTypeDelta {
        RuntimeTypingOverlayTypeDelta {
            base_len: self.base_len,
            types: self.types,
        }
    }
}

/// Bounded overlay for explicitly constructed type forms.
#[derive(Clone, Debug, Default)]
pub struct RuntimeTypingOverlay {
    pub kinds: Vec<RuntimeOverlayKindNode>,
    pub types: Vec<RuntimeOverlayTypeNode>,
    pub kind_interner: HashMap<RuntimeOverlayKindNode, RuntimeOverlayKindId>,
    pub type_interner: HashMap<RuntimeOverlayTypeNode, RuntimeOverlayTypeId>,
    pub bytes_used: usize,
}

impl RuntimeTypeOverlaySink for RuntimeTypingOverlay {
    fn type_ref(&mut self, node: RuntimeOverlayTypeNode) -> RuntimeTypeRef {
        RuntimeTypeRef::Overlay(self.intern_type(node))
    }
}

impl RuntimeTypingOverlay {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern_type(&mut self, node: RuntimeOverlayTypeNode) -> RuntimeOverlayTypeId {
        self.try_intern_type(node).expect("invalid trusted runtime Tuple formation")
    }

    pub(crate) fn try_intern_type(&mut self, mut node: RuntimeOverlayTypeNode) -> Option<RuntimeOverlayTypeId> {
        canonicalize_type_node(&mut node, |id| self.type_node(id))?;
        if let Some(&id) = self.type_interner.get(&node) {
            return Some(id);
        }
        let id = RuntimeOverlayTypeId(u32::try_from(self.types.len()).ok()?);
        self.types.push(node.clone());
        self.type_interner.insert(node, id);
        Some(id)
    }

    pub fn type_ref(&mut self, node: RuntimeOverlayTypeNode) -> RuntimeTypeRef {
        RuntimeTypeRef::Overlay(self.intern_type(node))
    }

    pub fn type_node(&self, id: RuntimeOverlayTypeId) -> Option<&RuntimeOverlayTypeNode> {
        self.types.get(id.0 as usize)
    }

    pub(crate) fn type_transaction(&self) -> RuntimeTypingOverlayTypeTransaction<'_> {
        RuntimeTypingOverlayTypeTransaction {
            base: self,
            base_len: self.types.len(),
            types: Vec::new(),
            interner: HashMap::new(),
        }
    }

    pub(crate) fn commit_type_delta(&mut self, delta: RuntimeTypingOverlayTypeDelta) {
        assert_eq!(
            self.types.len(),
            delta.base_len,
            "runtime typing overlay changed while a type transaction was active"
        );
        crate::perf_counter!(telos_observability::PerfCounter::RuntimeOverlayTypeNodesCommitted, delta.types.len());
        for node in delta.types {
            // Already normalized against the base and preceding staged nodes.
            if self.type_interner.contains_key(&node) {
                // The transaction assigns IDs against an unchanged append-only
                // base, so a pre-existing node here would invalidate the IDs
                // already embedded in later delta nodes.
                panic!("runtime typing overlay transaction lost canonical ID stability");
            }
            let id = RuntimeOverlayTypeId(self.types.len() as u32);
            self.types.push(node.clone());
            self.type_interner.insert(node, id);
        }
    }

    pub fn intern_kind(&mut self, node: RuntimeOverlayKindNode) -> RuntimeOverlayKindId {
        if let Some(&id) = self.kind_interner.get(&node) {
            return id;
        }
        let id = RuntimeOverlayKindId(self.kinds.len() as u32);
        self.kinds.push(node.clone());
        self.kind_interner.insert(node, id);
        id
    }

    pub fn kind_ref(&mut self, node: RuntimeOverlayKindNode) -> crate::typing::handle::RuntimeKindRef {
        crate::typing::handle::RuntimeKindRef::Overlay(self.intern_kind(node))
    }

    pub fn kind_node(&self, id: RuntimeOverlayKindId) -> Option<&RuntimeOverlayKindNode> {
        self.kinds.get(id.0 as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_tuple_overlay_checked_and_transactional_formation() {
        use RuntimeOverlayTypeNode as N;
        use RuntimePackRemainder as R;
        let mut overlay = RuntimeTypingOverlay::new();
        let unit = overlay.type_ref(N::Special("Unit".into()));
        let never = overlay.type_ref(N::Special("Never".into()));
        let pack = overlay.type_ref(N::TypePack(Box::new([])));
        assert_eq!(overlay.type_ref(N::Tuple(Box::new([]))), unit);
        assert_eq!(
            overlay.type_ref(N::OpenTuple {
                elements: Box::new([]),
                positional_remainder: R::Typed(never),
                labeled_remainder: R::None
            }),
            unit
        );
        let element = |label: Option<&str>, ty| RuntimeTupleElement {
            label: label.map(Into::into),
            ty,
        };
        let before = overlay.types.len();
        for elements in [
            vec![element(Some("x"), unit), element(None, unit)].into_boxed_slice(),
            vec![element(Some("x"), unit), element(Some("x"), unit)].into_boxed_slice(),
            vec![element(None, pack)].into_boxed_slice(),
            vec![element(None, RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(u32::MAX)))].into_boxed_slice(),
        ] {
            assert!(overlay.try_intern_type(N::Tuple(elements)).is_none());
        }
        assert_eq!(overlay.types.len(), before);
        let fixed = Box::new([element(Some("z"), never), element(Some("a"), unit)]);
        let closed = overlay.type_ref(N::Tuple(fixed.clone()));
        let mut tx = overlay.type_transaction();
        assert_eq!(
            tx.type_ref(N::OpenTuple {
                elements: fixed,
                positional_remainder: R::Typed(never),
                labeled_remainder: R::None
            }),
            closed
        );
        let any = tx.type_ref(N::Special("Any".into()));
        let staged = tx.type_ref(N::Tuple(Box::new([element(None, any)])));
        let delta = tx.finish();
        overlay.commit_type_delta(delta);
        let RuntimeTypeRef::Overlay(id) = staged else { panic!("expected overlay") };
        assert!(matches!(overlay.type_node(id), Some(N::Tuple(elements)) if elements[0].ty == any));
    }

    #[test]
    fn type_transaction_preserves_ids_and_commits_only_new_nodes() {
        let mut overlay = RuntimeTypingOverlay::new();
        let any = overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
        let base_len = overlay.types.len();

        let mut transaction = overlay.type_transaction();
        assert_eq!(
            RuntimeTypeOverlaySink::type_ref(&mut transaction, RuntimeOverlayTypeNode::Special("Any".into())),
            any,
            "transaction must reuse canonical nodes from the installed overlay"
        );
        let first = RuntimeTypeOverlaySink::type_ref(&mut transaction, RuntimeOverlayTypeNode::Special("Unit".into()));
        let repeated = RuntimeTypeOverlaySink::type_ref(&mut transaction, RuntimeOverlayTypeNode::Special("Unit".into()));
        assert_eq!(first, repeated, "transaction-local interning must preserve provisional IDs");
        let second = RuntimeTypeOverlaySink::type_ref(&mut transaction, RuntimeOverlayTypeNode::Special("Never".into()));
        assert_eq!(first, RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(base_len as u32)));
        assert_eq!(second, RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(base_len as u32 + 1)));

        let delta = transaction.finish();
        overlay.commit_type_delta(delta);
        assert_eq!(overlay.types.len(), base_len + 2);
        assert_eq!(overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into())), first);
        assert_eq!(overlay.type_ref(RuntimeOverlayTypeNode::Special("Never".into())), second);

        let before_drop = overlay.types.len();
        {
            let mut abandoned = overlay.type_transaction();
            let _ = RuntimeTypeOverlaySink::type_ref(&mut abandoned, RuntimeOverlayTypeNode::Special("Dropped".into()));
        }
        assert_eq!(
            overlay.types.len(),
            before_drop,
            "dropping an uncommitted transaction must leave the overlay unchanged"
        );
    }
}
