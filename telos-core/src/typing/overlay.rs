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
}

/// Ground result-only Rekey witness produced by trusted compiler/runtime
/// correspondence machinery.
///
/// This is intentionally crate-private. It does not prove mapping provenance by
/// itself; the future proxy/Transformer synthesis path must construct it only
/// after grounding compiler-certified result-map metadata.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct RuntimeResultRekeyWitness {
    source_surface: RuntimeTypeRef,
    target_surface: RuntimeTypeRef,
    mapped_result: RuntimeTypeRef,
}

impl RuntimeResultRekeyWitness {
    pub(crate) fn new(source_surface: RuntimeTypeRef, target_surface: RuntimeTypeRef, mapped_result: RuntimeTypeRef) -> Self {
        Self {
            source_surface,
            target_surface,
            mapped_result,
        }
    }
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
        if let RuntimeOverlayTypeNode::Pack(elements) = &mut node {
            elements.sort_by(|left, right| left.label.cmp(&right.label));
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

    /// Constructs the target ground call key for result-only
    /// `Rekey<source_arm, T>`.
    ///
    /// The caller must already possess compiler-certified result-map
    /// correspondence and a ground mapped result. This operation performs no
    /// surface-row guessing and never upgrades the target key to
    /// `Intercepted<T>`.
    pub(crate) fn rekey_result_call_key(&mut self, source_arm: RuntimeTypeRef, witness: &RuntimeResultRekeyWitness) -> Option<RuntimeTypeRef> {
        let RuntimeTypeRef::Overlay(id) = source_arm else {
            return None;
        };
        let RuntimeOverlayTypeNode::CallKey(source) = self.type_node(id)?.clone() else {
            return None;
        };

        if source.kind != RuntimeCallEvidenceKind::InterceptedArm || source.surface != witness.source_surface {
            return None;
        }

        Some(self.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(RuntimeCallKey {
            surface: witness.target_surface,
            selector: source.selector,
            generics: source.generics.clone(),
            pack: source.pack.clone(),
            result: witness.mapped_result,
            kind: RuntimeCallEvidenceKind::ProvenCall,
        }))))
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
mod rekey_tests {
    use super::{RuntimeCallEvidenceKind, RuntimeCallKey, RuntimeCallKeyPack, RuntimeOverlayTypeNode, RuntimeResultRekeyWitness, RuntimeTypingOverlay};
    use crate::interner::Symbol;

    #[test]
    fn result_rekey_preserves_source_call_identity_and_clears_intercepted() {
        let mut overlay = RuntimeTypingOverlay::new();
        let source_surface = overlay.type_ref(RuntimeOverlayTypeNode::Special("SourceSurface".into()));
        let target_surface = overlay.type_ref(RuntimeOverlayTypeNode::Special("TargetSurface".into()));
        let pack = overlay.type_ref(RuntimeOverlayTypeNode::Special("ArmPack".into()));
        let generic = overlay.type_ref(RuntimeOverlayTypeNode::Special("G".into()));
        let source_result = overlay.type_ref(RuntimeOverlayTypeNode::Special("SourceResult".into()));
        let mapped_result = overlay.type_ref(RuntimeOverlayTypeNode::Special("MappedResult".into()));
        let selector = Symbol(7);

        let source_arm = overlay.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(RuntimeCallKey {
            surface: source_surface,
            selector,
            generics: Box::new([generic]),
            pack: RuntimeCallKeyPack::Caller(pack),
            result: source_result,
            kind: RuntimeCallEvidenceKind::InterceptedArm,
        })));
        let witness = RuntimeResultRekeyWitness::new(source_surface, target_surface, mapped_result);

        let target = overlay
            .rekey_result_call_key(source_arm, &witness)
            .expect("intercepted source Arm should rekey");
        let crate::typing::RuntimeTypeRef::Overlay(target_id) = target else {
            panic!("rekeyed call key must be an overlay type");
        };
        let RuntimeOverlayTypeNode::CallKey(target_key) = overlay.type_node(target_id).expect("target key") else {
            panic!("rekey result must be a call key");
        };

        assert_eq!(target_key.surface, target_surface);
        assert_eq!(target_key.selector, selector);
        assert_eq!(target_key.generics.as_ref(), &[generic]);
        assert_eq!(target_key.pack, RuntimeCallKeyPack::Caller(pack));
        assert_eq!(target_key.result, mapped_result);
        assert_eq!(target_key.kind, RuntimeCallEvidenceKind::ProvenCall);
    }

    #[test]
    fn result_rekey_rejects_non_intercepted_or_wrong_source_surface() {
        let mut overlay = RuntimeTypingOverlay::new();
        let source_surface = overlay.type_ref(RuntimeOverlayTypeNode::Special("SourceSurface".into()));
        let other_surface = overlay.type_ref(RuntimeOverlayTypeNode::Special("OtherSurface".into()));
        let target_surface = overlay.type_ref(RuntimeOverlayTypeNode::Special("TargetSurface".into()));
        let pack = overlay.type_ref(RuntimeOverlayTypeNode::Special("ArmPack".into()));
        let result = overlay.type_ref(RuntimeOverlayTypeNode::Special("Result".into()));

        let ordinary = overlay.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(RuntimeCallKey {
            surface: source_surface,
            selector: Symbol(9),
            generics: Box::new([]),
            pack: RuntimeCallKeyPack::Caller(pack),
            result,
            kind: RuntimeCallEvidenceKind::DeclaredArm,
        })));
        let witness = RuntimeResultRekeyWitness::new(source_surface, target_surface, result);
        assert!(overlay.rekey_result_call_key(ordinary, &witness).is_none());

        let intercepted = overlay.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(RuntimeCallKey {
            surface: source_surface,
            selector: Symbol(9),
            generics: Box::new([]),
            pack: RuntimeCallKeyPack::Caller(pack),
            result,
            kind: RuntimeCallEvidenceKind::InterceptedArm,
        })));
        let wrong = RuntimeResultRekeyWitness::new(other_surface, target_surface, result);
        assert!(overlay.rekey_result_call_key(intercepted, &wrong).is_none());
    }
}
