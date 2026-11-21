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
    Applied {
        origin: RuntimeTypeRef,
        arguments: Box<[RuntimeStaticArgument]>,
    },
    Union(Box<[RuntimeTypeRef]>),
    Tuple(Box<[RuntimeTupleElement]>),
    /// Closed argument pack with positional order and canonical labeled entries.
    Pack(Box<[RuntimeTupleElement]>),
    /// Ground open argument Pack. Fixed elements retain selector order while
    /// typed remainders carry their substituted runtime element contracts.
    OpenPack {
        elements: Box<[RuntimeTupleElement]>,
        positional_remainder: RuntimePackRemainder,
        labeled_remainder: RuntimePackRemainder,
    },
    Record(Box<[RuntimeRecordField]>),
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
    pub pattern: Box<str>,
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
pub struct RuntimeCallableParameter {
    pub label: Option<Box<str>>,
    pub ty: RuntimeTypeRef,
    pub rest: bool,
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

impl RuntimeTypingOverlay {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern_type(&mut self, mut node: RuntimeOverlayTypeNode) -> RuntimeOverlayTypeId {
        match &mut node {
            RuntimeOverlayTypeNode::Pack(elements) | RuntimeOverlayTypeNode::OpenPack { elements, .. } => {
                elements.sort_by(|left, right| left.label.cmp(&right.label));
            }
            _ => {}
        }
        if let Some(&id) = self.type_interner.get(&node) {
            return id;
        }
        let id = RuntimeOverlayTypeId(self.types.len() as u32);
        self.types.push(node.clone());
        self.type_interner.insert(node, id);
        id
    }

    pub fn type_ref(&mut self, node: RuntimeOverlayTypeNode) -> RuntimeTypeRef {
        RuntimeTypeRef::Overlay(self.intern_type(node))
    }

    pub fn type_node(&self, id: RuntimeOverlayTypeId) -> Option<&RuntimeOverlayTypeNode> {
        self.types.get(id.0 as usize)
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
