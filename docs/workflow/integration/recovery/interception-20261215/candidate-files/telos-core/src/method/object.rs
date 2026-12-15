use crate::error::{RuntimeError, VmDriveResult};
use crate::heap::{ClassId, Heap, ObjRef};
use crate::interner::Symbol;
use crate::value::Value;
use crate::vm::VM;

use super::{Signature, SignatureKind};

/// Result of entering a callable from a native method.
///
/// `Returned` completes the current native activation. `EnteredFrame` means the
/// native method rewrote the current stack window and pushed a bytecode frame;
/// the dispatch loop must continue with that frame instead of recursively
/// calling `run_until`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CallOutcome {
    /// Native work completed immediately.
    Returned(Value),
    /// A bytecode activation was pushed onto the current VM loop.
    EnteredFrame,
    /// A VM-owned control activation was pushed onto the control stack.
    EnteredControl,
    /// Execution switched to another fiber.
    SwitchedFiber,
}

/// The old native ABI, retained only as a mechanical migration adapter.
pub type LegacyPrimitiveFn = fn(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> VmDriveResult<Value>;

/// Compact 24-byte label slice shared across `InvocationLayout`,
/// `ActiveRestWindow`, and `DynamicSelectorKey` (`P08`/`P09`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SmallLabelSlice {
    Empty,
    Inline { len: u8, syms: [Symbol; 4] },
    Heap(std::sync::Arc<[Symbol]>),
}

const _: () = assert!(std::mem::size_of::<SmallLabelSlice>() == 24);

impl SmallLabelSlice {
    #[inline]
    pub fn from_slice(syms: &[Symbol]) -> Self {
        match syms.len() {
            0 => Self::Empty,
            1..=4 => {
                let mut buf = [Symbol(0); 4];
                buf[..syms.len()].copy_from_slice(syms);
                Self::Inline {
                    len: syms.len() as u8,
                    syms: buf,
                }
            }
            _ => Self::Heap(std::sync::Arc::from(syms)),
        }
    }

    #[inline]
    pub fn from_vec(syms: Vec<Symbol>) -> Self {
        Self::from_slice(&syms)
    }

    #[inline]
    pub fn as_slice(&self) -> &[Symbol] {
        match self {
            Self::Empty => &[],
            Self::Inline { len, syms } => &syms[..usize::from(*len)],
            Self::Heap(arc) => arc,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
}

impl From<Box<[Symbol]>> for SmallLabelSlice {
    #[inline]
    fn from(value: Box<[Symbol]>) -> Self {
        if value.is_empty() {
            Self::Empty
        } else if value.len() <= 4 {
            Self::from_slice(&value)
        } else {
            Self::Heap(std::sync::Arc::from(value))
        }
    }
}

impl<const N: usize> From<[Symbol; N]> for SmallLabelSlice {
    #[inline]
    fn from(value: [Symbol; N]) -> Self {
        Self::from_slice(&value[..])
    }
}

impl From<Vec<Symbol>> for SmallLabelSlice {
    #[inline]
    fn from(value: Vec<Symbol>) -> Self {
        Self::from_slice(&value)
    }
}

impl From<&[Symbol]> for SmallLabelSlice {
    #[inline]
    fn from(value: &[Symbol]) -> Self {
        Self::from_slice(value)
    }
}

/// The physical argument lanes for one selector-shaped invocation.
///
/// Selector slots describe behavior identity. This layout describes the
/// values occupying the runtime window: structural positional values,
/// structural labeled values, and (for setters) the distinguished trailing
/// assigned value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvocationLayout {
    structural_positionals: usize,
    labels: SmallLabelSlice,
    setter_value: bool,
}

impl InvocationLayout {
    /// Creates an ordinary method/getter/subscript-get layout.
    pub(crate) fn ordinary(structural_positionals: usize, labels: impl Into<SmallLabelSlice>) -> Self {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.layout += 1);
        Self {
            structural_positionals,
            labels: labels.into(),
            setter_value: false,
        }
    }

    /// Creates a setter layout with a distinguished trailing value lane.
    pub(crate) fn setter(structural_positionals: usize, labels: impl Into<SmallLabelSlice>) -> Self {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.layout += 1);
        Self {
            structural_positionals,
            labels: labels.into(),
            setter_value: true,
        }
    }

    /// Returns the number of structural positional values.
    pub fn structural_positionals(&self) -> usize {
        self.structural_positionals
    }

    /// Returns structural labels in their physical call order.
    pub fn labels(&self) -> &[Symbol] {
        self.labels.as_slice()
    }

    /// Returns the number of structural labeled values.
    pub fn labeled_count(&self) -> usize {
        self.labels.len()
    }

    /// Returns whether this invocation has a distinguished setter value lane.
    pub fn has_setter_value(&self) -> bool {
        self.setter_value
    }

    /// Returns the number of values after the receiver in the physical stack window.
    pub fn physical_arity(&self) -> usize {
        self.structural_positionals + self.labels.len() + usize::from(self.setter_value)
    }

    /// Validates the lane invariant required by a resolved signature kind.
    #[cfg(test)]
    pub(crate) fn validate_for_kind(&self, kind: SignatureKind) -> Result<(), RuntimeError> {
        Self::validate_parts_for_kind(kind, self.structural_positionals, self.labels.len(), self.setter_value)
    }

    fn validate_parts_for_kind(kind: SignatureKind, structural_positionals: usize, labeled_slots: usize, setter_value: bool) -> Result<(), RuntimeError> {
        let requires_setter = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
        if setter_value != requires_setter {
            return Err(RuntimeError::Internal(format!(
                "invocation layout setter lane does not match signature kind {kind:?}"
            )));
        }

        match kind {
            SignatureKind::Getter | SignatureKind::Setter if structural_positionals != 0 || labeled_slots != 0 => {
                Err(RuntimeError::Internal(format!("accessor invocation layout has structural lanes for {kind:?}")))
            }
            SignatureKind::Method(slots) | SignatureKind::SubscriptGet(slots) | SignatureKind::SubscriptSet(slots)
                if structural_positionals + labeled_slots != slots as usize =>
            {
                Err(RuntimeError::Internal(format!(
                    "invocation layout has {} structural slots for {kind:?}",
                    structural_positionals + labeled_slots
                )))
            }
            _ => Ok(()),
        }
    }

    /// Validates a selected invocation against the complete runtime signature.
    /// Exact signatures must match their structural slot count and positional
    /// decomposition. Rest signatures validate their fixed prefix and capture
    /// mode through `RestLayout`; setter values remain a separate lane.
    pub(crate) fn validate_for_signature(&self, signature: &Signature) -> Result<(), RuntimeError> {
        Self::validate_signature_shape(signature, self.structural_positionals, self.labels.as_slice(), self.setter_value)
    }

    /// Shared shape validator used both by invocation layouts and rest-family
    /// lookup, so candidate selection and activation enforce the same contract.
    pub(crate) fn validate_signature_shape(
        signature: &Signature,
        structural_positionals: usize,
        labels: &[Symbol],
        setter_value: bool,
    ) -> Result<(), RuntimeError> {
        if let Some(rest) = signature.rest.as_ref() {
            let SignatureKind::Method(structural_slots) = signature.kind else {
                return Err(RuntimeError::Internal(format!(
                    "rest signature has non-method selector kind {:?}",
                    signature.kind
                )));
            };
            let fixed_structural_slots = rest.fixed_positionals() as usize + rest.fixed_labels().len();
            if structural_slots as usize != fixed_structural_slots || signature.positional_arity as usize != rest.fixed_positionals() as usize {
                return Err(RuntimeError::Internal(format!(
                    "rest signature metadata disagrees with fixed layout: kind={:?}, positional arity={}, fixed positionals={}, fixed labels={}",
                    signature.kind,
                    signature.positional_arity,
                    rest.fixed_positionals(),
                    rest.fixed_labels().len()
                )));
            }
            if setter_value || !rest.accepts(structural_positionals, labels) {
                return Err(RuntimeError::Arity {
                    signature: "call",
                    expected: signature.positional_arity as usize,
                    found: structural_positionals + labels.len() + usize::from(setter_value),
                });
            }
            return Ok(());
        }

        Self::validate_parts_for_kind(signature.kind, structural_positionals, labels.len(), setter_value)?;

        let setter_lane = u8::from(matches!(signature.kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_)));
        let expected_positionals = signature
            .positional_arity
            .checked_sub(setter_lane)
            .ok_or_else(|| RuntimeError::Internal(format!("signature positional arity {} omits its setter value lane", signature.positional_arity)))?
            as usize;
        let structural_slots = match signature.kind {
            SignatureKind::Method(slots) | SignatureKind::SubscriptGet(slots) | SignatureKind::SubscriptSet(slots) => slots as usize,
            SignatureKind::Getter | SignatureKind::Setter => 0,
        };
        let expected_labels = structural_slots.checked_sub(expected_positionals).ok_or_else(|| {
            RuntimeError::Internal(format!(
                "signature positional arity {} exceeds its {structural_slots} structural slots",
                signature.positional_arity
            ))
        })?;
        if structural_positionals != expected_positionals || labels.len() != expected_labels {
            return Err(RuntimeError::Internal(format!(
                "invocation layout has {structural_positionals} positional and {} labeled slots for signature {:?} with {expected_positionals} positional and {expected_labels} labeled slots",
                labels.len(),
                signature.kind
            )));
        }
        Ok(())
    }

    /// Validates that this layout describes exactly the stack window beginning
    /// at `receiver_index`. Invocation windows are topmost when dispatch starts.
    pub(crate) fn validate_window(&self, receiver_index: usize, stack_len: usize) -> Result<(), RuntimeError> {
        let expected_end = receiver_index
            .checked_add(1)
            .and_then(|start| start.checked_add(self.physical_arity()))
            .ok_or_else(|| RuntimeError::Internal("invocation window bounds overflow".into()))?;
        if expected_end != stack_len {
            return Err(RuntimeError::Internal(format!(
                "invocation layout expects stack window [{receiver_index}..{expected_end}), stack ends at {stack_len}"
            )));
        }
        Ok(())
    }
}

/// Runtime access origin representing the defining module, owning package, and project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RuntimeAccessOrigin {
    pub module: Option<ObjRef>,
    pub package: Option<ObjRef>,
    pub project: Option<telos_modules::ProjectIdentity>,
}

impl RuntimeAccessOrigin {
    pub const fn universe() -> Self {
        Self {
            module: None,
            package: None,
            project: Some(telos_modules::ProjectIdentity::Universe),
        }
    }

    pub const fn none() -> Self {
        Self {
            module: None,
            package: None,
            project: None,
        }
    }
}

/// A compact, non-borrowing view of the current argument window.
///
/// `labels` is always pre-decoded: it is populated at the call site from the
/// already-interned selector constituents, so the Family hot path never has to
/// call `decode_selector()` to recover them. The lane counts and offsets are
/// delegated to [`InvocationLayout`], which keeps setter values out of the
/// ordinary positional lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArgumentView {
    receiver_index: usize,
    layout: InvocationLayout,
    caller_access: Option<ClassId>,
    caller_origin: RuntimeAccessOrigin,
}

#[cfg(test)]
mod tests {
    use super::{ArgumentView, InvocationLayout, RuntimeAccessOrigin};
    use crate::interner::Symbol;
    use crate::value::Value;
    use crate::vm::VM;

    #[test]
    fn argument_view_keeps_labeled_and_setter_offsets_independent() {
        let mut vm = VM::new();
        vm.stack = vec![Value::nil(), Value::int(10), Value::int(20), Value::bool(true), Value::int(99)];
        let view = ArgumentView::from_layout(0, InvocationLayout::setter(2, [Symbol(7)]), None, RuntimeAccessOrigin::none());

        assert_eq!(view.positional(&vm, 0), Some(Value::int(10)));
        assert_eq!(view.positional(&vm, 1), Some(Value::int(20)));
        assert_eq!(view.labeled_value(&vm, 0), Some(Value::bool(true)));
        assert_eq!(view.setter_value(&vm), Some(Value::int(99)));
        assert_eq!(view.physical_arity(), 4);
    }
}

impl ArgumentView {
    /// Describes an ordinary selector-shaped window at `receiver_index`.
    pub(crate) fn ordinary_window(
        receiver_index: usize,
        structural_positionals: usize,
        labels: Box<[Symbol]>,
        caller_access: Option<ClassId>,
        caller_origin: RuntimeAccessOrigin,
    ) -> Self {
        Self::from_layout(
            receiver_index,
            InvocationLayout::ordinary(structural_positionals, labels),
            caller_access,
            caller_origin,
        )
    }

    /// Describes a setter-shaped window at `receiver_index`.
    pub(crate) fn setter_window(
        receiver_index: usize,
        structural_positionals: usize,
        labels: Box<[Symbol]>,
        caller_access: Option<ClassId>,
        caller_origin: RuntimeAccessOrigin,
    ) -> Self {
        Self::from_layout(
            receiver_index,
            InvocationLayout::setter(structural_positionals, labels),
            caller_access,
            caller_origin,
        )
    }

    /// Builds a view from an explicit invocation layout.
    pub(crate) fn from_layout(receiver_index: usize, layout: InvocationLayout, caller_access: Option<ClassId>, caller_origin: RuntimeAccessOrigin) -> Self {
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.argument_view += 1);
        Self {
            receiver_index,
            layout,
            caller_access,
            caller_origin,
        }
    }

    /// Number of positional values in the argument lane.
    pub fn positional_count(&self) -> usize {
        self.layout.structural_positionals()
    }

    /// Number of labeled values in the argument lane.
    pub fn labeled_count(&self) -> usize {
        self.layout.labeled_count()
    }

    /// Returns positional value `index`.
    pub fn positional(&self, vm: &VM, index: usize) -> Option<Value> {
        if index >= self.positional_count() {
            return None;
        }
        self.receiver_index
            .checked_add(1)?
            .checked_add(index)
            .and_then(|offset| vm.stack.get(offset).copied())
    }

    /// Returns labeled value `index` in label order.
    pub fn labeled_value(&self, vm: &VM, index: usize) -> Option<Value> {
        if index >= self.labeled_count() {
            return None;
        }
        self.receiver_index
            .checked_add(1)?
            .checked_add(self.positional_count())?
            .checked_add(index)
            .and_then(|offset| vm.stack.get(offset).copied())
    }

    /// Returns the distinguished setter value, when this is a setter window.
    pub fn setter_value(&self, vm: &VM) -> Option<Value> {
        if !self.layout.has_setter_value() {
            return None;
        }
        self.receiver_index
            .checked_add(self.layout.physical_arity())
            .and_then(|offset| vm.stack.get(offset).copied())
    }

    /// Returns the label for labeled lane position `index`.
    pub fn label(&self, index: usize) -> Option<Symbol> {
        self.layout.labels().get(index).copied()
    }

    /// Returns pre-decoded label symbols in call order.
    ///
    /// Never calls `decode_selector()`; labels were decoded once at call-site
    /// construction and cached in this view.
    pub fn labels(&self) -> &[Symbol] {
        self.layout.labels()
    }

    /// Returns the invocation lane metadata backing this view.
    pub(crate) fn layout(&self) -> &InvocationLayout {
        &self.layout
    }

    /// Returns whether this view carries a distinguished setter value.
    pub fn has_setter_value(&self) -> bool {
        self.layout.has_setter_value()
    }

    /// Returns the physical argument arity after the receiver.
    pub fn physical_arity(&self) -> usize {
        self.layout.physical_arity()
    }

    /// Returns the source stack receiver index for VM activation helpers.
    pub(crate) fn receiver_index(&self) -> usize {
        self.receiver_index
    }

    /// Returns the caller authority captured before entering the native gateway.
    pub(crate) fn caller_authority(&self) -> (Option<ClassId>, RuntimeAccessOrigin) {
        (self.caller_access, self.caller_origin)
    }

    /// Returns a view with a newly resolved selector and invocation layout.
    pub(crate) fn with_layout(self, layout: InvocationLayout) -> Self {
        Self {
            receiver_index: self.receiver_index,
            layout,
            caller_access: self.caller_access,
            caller_origin: self.caller_origin,
        }
    }

    /// Reclassifies a unary ordinary method window as a named setter window.
    ///
    /// `Family.set(_)` receives one ordinary positional argument at its public
    /// protocol boundary. The captured setter receives the same physical value
    /// as its dedicated trailing lane, so this operation changes metadata only.
    pub(crate) fn reclassify_unary_method_as_setter(mut self) -> Result<Self, RuntimeError> {
        if self.has_setter_value() || self.positional_count() != 1 || self.labeled_count() != 0 {
            return Err(RuntimeError::Internal("Family.set(_) requires one ordinary positional value".into()));
        }
        self.layout = InvocationLayout::setter(0, Box::default());
        Ok(self)
    }
}

/// Native Rust method implementation.
///
/// `Shape` is the ratified ABI. `Legacy` is an internal compatibility arm used
/// to migrate the existing fixed-arity primitive corpus mechanically; the VM
/// feeds it an on-stack small buffer and allocates only for unusually wide
/// legacy calls.
#[derive(Clone, Copy)]
pub enum PrimitiveFn {
    /// Shape-aware primitive ABI.
    Shape(fn(&mut VM, Value, ArgumentView) -> VmDriveResult<CallOutcome>),
    /// Temporary adapter for existing fixed-arity primitives.
    Legacy(LegacyPrimitiveFn),
}

impl std::fmt::Debug for PrimitiveFn {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Shape(_) => "PrimitiveFn::Shape",
            Self::Legacy(_) => "PrimitiveFn::Legacy",
        })
    }
}

/// Runtime projection descriptor for non-closure module behavior routes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleProjection {
    /// Reads a live module global slot.
    BindingGet(crate::modules::BindingRef),
    /// Writes a mutable module global slot.
    BindingSet(crate::modules::BindingRef),
    /// Lazily resolves and reads a source-owned static constant.
    StaticConstantGet(crate::modules::RuntimeStaticConstantRef),
    /// Returns a canonical child or re-exported module object.
    ModuleGet(ObjRef),
    /// Forwards an aliased or re-exported module function route to its canonical method and defining module receiver.
    ForwardMethod { target_method: ObjRef, receiver: ObjRef },
}

/// Rest-specific metadata for a source-owned symbolic proxy stub.
///
/// Boxed out of [`ProxyStubRuntimeSpec`] so exact proxy stubs pay only one
/// `Option<Box<...>>` pointer.
#[derive(Debug, Clone)]
pub struct ProxyRestStubSpec {
    /// Declaration envelope of the source-owned symbolic stub. The cache key
    /// uses this domain, while `Signature` uses the physical declaration spelling.
    pub domain: telos_common::selector::SelectorDomain,
    /// Per-arm effective selector domains, aligned 1:1 with `exposed_arms` and
    /// `source_arms`.
    pub effective_domains: Box<[telos_common::selector::SelectorDomain]>,
    /// Original certified source rest arms when the exposed arms are
    /// result-mapped. `None` means `exposed_arms` are the source declaration.
    pub source_arms: Option<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>>,
}

/// Immutable typed-interception metadata attached to one generated proxy stub.
///
/// The descriptor contains only generated-class state. Target/interceptor
/// values and captured authority/witness state belong to the proxy instance.
#[derive(Debug, Clone)]
pub struct ProxyStubRuntimeSpec {
    /// Exposed source surface `S` shared by every stub of the generated type.
    pub source_surface: crate::typing::RuntimeTypeRef,
    /// Source-owned exposed route contracts, including closed nominal overload
    /// families (mapped through FR for transforming proxies). None denotes a
    /// nominal path that retains individual declaration metadata or binders.
    /// These are descriptive contracts, never executable target handles.
    pub exposed_arms: Option<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>>,
    /// Unmapped fixed source contracts aligned with exposed_arms. Present
    /// only for nonidentity argument transformation; these are declaration
    /// contracts, not selected target bodies.
    pub fixed_source_arms: Option<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>>,
    /// Source-owned symbolic rest metadata, present iff this stub represents
    /// a certified rest declaration.
    pub rest: Option<Box<ProxyRestStubSpec>>,
    /// Source-owned callable identities certified for specialized invocations
    /// (`RouteHead` or stacked generic routes lacking a single `method_semantics` row).
    pub source_binders: Box<[telos_type_meta::identity::StableCallableRef]>,
    /// What the stub does with an incoming send.
    pub delivery: ProxyStubDelivery,
    /// Hidden instance slot holding the wrapped target.
    pub target_slot: u16,
}

impl ProxyStubRuntimeSpec {
    /// Declaration envelope of a source-owned symbolic rest stub, if any.
    pub fn rest_domain(&self) -> Option<&telos_common::selector::SelectorDomain> {
        self.rest.as_ref().map(|rest| &rest.domain)
    }

    /// Per-arm effective domains aligned 1:1 with `exposed_arms`, if any.
    pub fn effective_domains(&self) -> Option<&[telos_common::selector::SelectorDomain]> {
        self.rest.as_ref().map(|rest| rest.effective_domains.as_ref())
    }

    /// Original unmapped source rest arms when `exposed_arms` are result-mapped.
    pub fn source_rest_arms(&self) -> Option<&[crate::typing::overlay::RuntimeSurfaceRouteArm]> {
        self.rest.as_ref().and_then(|rest| rest.source_arms.as_deref())
    }
}

/// Delivery mode of one generated proxy stub.
#[derive(Debug, Clone)]
pub enum ProxyStubDelivery {
    /// Capture the call and deliver it to the interceptor held in
    /// `interceptor_slot` (`Proxy(of:via:)`, `Proxy.transforming`).
    Intercept {
        /// Hidden instance slot holding the interceptor or transformer.
        interceptor_slot: u16,
    },
    /// Send straight to the target under the creator's authority, with no
    /// handler (`Capability.attenuate`).
    Forward,
}

/// The implementation strategy behind a [`MethodObject`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InheritedMethodAliasTarget {
    /// The immediate parent's direct selector row.
    Direct,
    /// One exact arm of the immediate parent's effective typed route.
    RouteArm { parent_rank: u16 },
}

/// Runtime state of a compiler-generated inherited executable alias.
#[derive(Debug, Clone)]
pub struct InheritedMethodAliasRuntime {
    pub target: InheritedMethodAliasTarget,
    /// Exact delegate resolved from the immediate parent publication. This is
    /// a traced heap edge, not a selector redispatch recipe.
    pub delegate: Option<ObjRef>,
}

#[derive(Debug, Clone, Copy)]
pub enum MethodKind {
    /// Telos code compiled to bytecode, by [`ClosureObject`](crate::heap::ClosureObject) handle.
    Closure(ObjRef),
    /// Source declaration whose executable base is its frozen attribute provider.
    AttributeProvided,
    /// A native Rust function for a core-library method.
    Primitive(PrimitiveFn),
    /// Generated runtime module-route projection.
    ModuleProjection(ModuleProjection),
    /// Runtime route head of a multi-arm typed selector entry. Its arms and
    /// their certified predicates live in [`MethodObject::route`]; invocation
    /// selects the least admitting arm and activates that arm's exact method,
    /// never recovering an implementation by selector.
    RouteHead,
    /// Generated runtime proxy stub.
    ProxyStub,
    /// Descendant-local projection of one inherited exact executable.
    InheritedAlias,
}

/// A certified predicate for one fixed runtime-tested route slot.
#[derive(Debug, Clone)]
pub enum RuntimeRoutePredicate {
    /// The slot admits every value.
    Always,
    /// At least one nominal class must admit the value.
    NominalAnyOf { first: ClassId, rest: Box<[ClassId]> },
}

impl RuntimeRoutePredicate {
    /// Class references held by this predicate, for heap tracing.
    pub fn iter(&self) -> impl Iterator<Item = &ClassId> {
        let (first, rest) = match self {
            Self::Always => (None, &[][..]),
            Self::NominalAnyOf { first, rest } => (Some(first), rest.as_ref()),
        };
        first.into_iter().chain(rest.iter())
    }
}

/// Certified runtime predicate payload of one typed route arm.
#[derive(Debug, Clone, Default)]
pub struct RouteArmRuntime {
    /// Canonical rank of the arm among its entry's arms.
    pub rank: u16,
    /// Number of arms in the entry.
    pub arm_count: u16,
    /// Number of fixed-slot runtime admission predicates the arm will receive.
    pub expected_slots: u16,
    /// Fixed route slots with their certified runtime admission predicates.
    pub slots: Vec<(u16, RuntimeRoutePredicate)>,
    /// Semantic diagnostic product projected into this VM's metadata pool.
    pub expected: Option<std::sync::Arc<[crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec]>>,
}

impl RouteArmRuntime {
    /// Whether every fixed-slot runtime admission predicate has been attached.
    pub fn is_complete(&self) -> bool {
        self.slots.len() == usize::from(self.expected_slots)
    }
}

/// Executable typed-route state carried by a method object.
#[derive(Debug, Clone)]
pub enum MethodRoute {
    /// This method is one exact typed route arm.
    Arm(RouteArmRuntime),
    /// This method is the single route head of a selector entry; `arms` holds
    /// each arm's exact method in canonical rank order.
    Head {
        /// Arm methods indexed by canonical rank.
        arms: Vec<Option<ObjRef>>,
    },
}

/// Precomputed fixed-slot coordinate map for a rest typed route (`OPT-032`).
#[derive(Debug, Clone)]
pub struct ValidatedRestRouteCoords {
    pub formal_to_fixed: Box<[Option<u16>]>,
    pub fixed_pos: u16,
}

/// Immutable, prevalidated execution plan for a complete typed route (`OPT-032`).
#[derive(Debug, Clone)]
pub struct ValidatedRoutePlan {
    pub arms: Box<[ObjRef]>,
    /// Sorted, unique discriminating formal slot coordinates.
    pub slots: Box<[u16]>,
    /// Row-major predicates: `predicates[rank * slots.len() + slot_index]`.
    pub predicates: Box<[RuntimeRoutePredicate]>,
    pub rest_coords: Option<ValidatedRestRouteCoords>,
    pub expected: std::sync::Arc<[crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec]>,
}

/// Publication-time state of a captured typed-route plan.
#[derive(Debug, Clone)]
pub enum RoutePlanState {
    Pending,
    Ready(std::sync::Arc<ValidatedRoutePlan>),
    Invalid(&'static str),
}

fn compile_route_plan(heap: &Heap, head: ObjRef, arms: &[Option<ObjRef>]) -> RoutePlanState {
    if arms.is_empty() {
        return RoutePlanState::Invalid("typed route head has no arms");
    }
    let head_method = heap.method(head);
    if !matches!(head_method.route.as_deref(), Some(MethodRoute::Head { .. })) {
        return RoutePlanState::Invalid("captured route head lost route identity");
    }
    let signature = &head_method.signature;
    let rest_coords = if let Some(rest) = signature.rest.as_ref() {
        let (cap0, cap1) = match rest.mode() {
            crate::method::RestMode::Positional { param_index }
            | crate::method::RestMode::Labeled { param_index }
            | crate::method::RestMode::Complete { param_index } => (usize::from(param_index), None),
            crate::method::RestMode::Split {
                positional_param_index,
                labeled_param_index,
            } => (usize::from(positional_param_index), Some(usize::from(labeled_param_index))),
        };
        let fixed_pos = rest.fixed_positionals();
        let fixed_count = usize::from(fixed_pos) + rest.fixed_labels().len();
        let formal_count = fixed_count + if cap1.is_some() { 2 } else { 1 };
        if cap0 >= formal_count || cap1.is_some_and(|c| c >= formal_count || c == cap0) {
            return RoutePlanState::Invalid("typed rest route capture coordinates are invalid");
        }
        let mut formal_to_fixed = Vec::with_capacity(formal_count);
        let mut fixed = 0u16;
        for slot in 0..formal_count {
            if slot == cap0 || cap1 == Some(slot) {
                formal_to_fixed.push(None);
            } else {
                formal_to_fixed.push(Some(fixed));
                fixed += 1;
            }
        }
        Some(ValidatedRestRouteCoords {
            formal_to_fixed: formal_to_fixed.into_boxed_slice(),
            fixed_pos: u16::from(fixed_pos),
        })
    } else {
        None
    };

    let mut arm_methods = Vec::with_capacity(arms.len());
    let mut runtimes = Vec::with_capacity(arms.len());
    let mut slot_order: Option<Vec<u16>> = None;
    let mut expected_product: Option<&std::sync::Arc<[crate::modules::semantic_lowering::RouteExpectedSlotLoweringSpec]>> = None;

    for (rank, arm_opt) in arms.iter().enumerate() {
        let Some(arm) = *arm_opt else {
            return RoutePlanState::Pending;
        };
        let arm_method = heap.method(arm);
        let Some(MethodRoute::Arm(runtime)) = arm_method.route.as_deref() else {
            return RoutePlanState::Invalid("typed route arm lost its predicate table");
        };
        if arm_method.signature.rest != signature.rest {
            return RoutePlanState::Invalid("typed route arm rest layout disagrees with head");
        }
        if !runtime.is_complete() {
            return RoutePlanState::Pending;
        }
        if usize::from(runtime.rank) != rank || usize::from(runtime.arm_count) != arms.len() {
            return RoutePlanState::Invalid("typed route arm rank or count is inconsistent");
        }
        let Some(expected) = runtime.expected.as_ref() else {
            return RoutePlanState::Invalid("typed route diagnostic product is not initialized");
        };
        if let Some(prev) = expected_product {
            if prev.as_ref() != expected.as_ref() {
                return RoutePlanState::Invalid("typed route arms disagree on diagnostic product");
            }
        } else {
            expected_product = Some(expected);
        }
        let mut slots = runtime.slots.iter().map(|(slot, _)| *slot).collect::<Vec<_>>();
        slots.sort_unstable();
        if slots.windows(2).any(|pair| pair[0] == pair[1]) {
            return RoutePlanState::Invalid("typed route predicate slot is invalid");
        }
        let valid_slot_bounds = if let Some(ref coords) = rest_coords {
            slots.iter().all(|&s| coords.formal_to_fixed.get(usize::from(s)).copied().flatten().is_some())
        } else {
            let physical_arity = match signature.kind {
                SignatureKind::Getter => 0,
                SignatureKind::Setter => 1,
                SignatureKind::Method(slots) | SignatureKind::SubscriptGet(slots) => usize::from(slots),
                SignatureKind::SubscriptSet(slots) => usize::from(slots) + 1,
            };
            slots.iter().all(|&s| usize::from(s) < physical_arity)
        };
        if !valid_slot_bounds {
            return RoutePlanState::Invalid("typed route predicate slot is invalid");
        }
        if let Some(ref prev_slots) = slot_order {
            if *prev_slots != slots {
                return RoutePlanState::Invalid("typed route arms disagree on predicate slots");
            }
        } else {
            slot_order = Some(slots);
        }
        arm_methods.push(arm);
        runtimes.push(runtime);
    }

    let slots = slot_order.unwrap_or_default();
    let Some(expected) = expected_product else {
        return RoutePlanState::Invalid("typed route diagnostic product is absent");
    };
    if expected.len() != slots.len()
        || expected.iter().zip(&slots).any(|(product, slot)| {
            product.slot != *slot
                || product.arm_atoms.len() != arms.len()
                || product.arm_always.len() != arms.len()
                || product.subtype_of.len() != product.atoms.len()
                || product.arm_atoms.iter().flatten().any(|atom| usize::from(*atom) >= product.atoms.len())
                || product.subtype_of.iter().flatten().any(|atom| usize::from(*atom) >= product.atoms.len())
        })
    {
        return RoutePlanState::Invalid("typed route diagnostic product has an invalid shape");
    }

    let mut predicates = Vec::with_capacity(arms.len() * slots.len());
    for (rank, runtime) in runtimes.iter().enumerate() {
        for product in expected.iter() {
            let Some((_, predicate)) = runtime.slots.iter().find(|(slot, _)| *slot == product.slot) else {
                return RoutePlanState::Invalid("typed route predicate slot is missing");
            };
            let always = matches!(predicate, RuntimeRoutePredicate::Always);
            if product.arm_always[rank] != always || product.arm_atoms[rank].is_empty() != always {
                return RoutePlanState::Invalid("typed route predicate and diagnostic product disagree");
            }
            predicates.push(predicate.clone());
        }
    }

    RoutePlanState::Ready(std::sync::Arc::new(ValidatedRoutePlan {
        arms: arm_methods.into_boxed_slice(),
        slots: slots.into_boxed_slice(),
        predicates: predicates.into_boxed_slice(),
        rest_coords,
        expected: std::sync::Arc::clone(expected),
    }))
}

/// One immutable executable binding captured from a method dictionary.
///
/// Direct methods retain their exact method identity. Typed-route heads also
/// retain the canonical arm array visible at capture time, so later in-place
/// route-head updates cannot change an old dispatch world or MethodFamily.
#[derive(Debug, Clone)]
pub enum FrozenMethodBinding {
    Direct(ObjRef),
    Route {
        head: ObjRef,
        arms: std::sync::Arc<[Option<ObjRef>]>,
        plan: RoutePlanState,
    },
}

impl PartialEq for FrozenMethodBinding {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Direct(a), Self::Direct(b)) => a == b,
            (Self::Route { head: h1, arms: a1, .. }, Self::Route { head: h2, arms: a2, .. }) => h1 == h2 && a1 == a2,
            _ => false,
        }
    }
}

impl Eq for FrozenMethodBinding {}

impl std::hash::Hash for FrozenMethodBinding {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Direct(m) => m.hash(state),
            Self::Route { head, arms, .. } => {
                head.hash(state);
                arms.hash(state);
            }
        }
    }
}

impl FrozenMethodBinding {
    pub(crate) fn capture(heap: &Heap, method: ObjRef) -> Self {
        match heap.method(method).route.as_deref() {
            Some(MethodRoute::Head { arms }) => {
                let arms_arc: std::sync::Arc<[Option<ObjRef>]> = std::sync::Arc::from(arms.clone().into_boxed_slice());
                let plan = compile_route_plan(heap, method, &arms_arc);
                Self::Route {
                    head: method,
                    arms: arms_arc,
                    plan,
                }
            }
            _ => Self::Direct(method),
        }
    }

    pub fn head(&self) -> ObjRef {
        match self {
            Self::Direct(method) => *method,
            Self::Route { head, .. } => *head,
        }
    }

    pub fn route_arms(&self) -> Option<&[Option<ObjRef>]> {
        match self {
            Self::Direct(_) => None,
            Self::Route { arms, .. } => Some(arms),
        }
    }

    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        push(self.head());
        if let Self::Route { arms, plan, .. } = self {
            for arm in arms.iter().flatten().copied() {
                push(arm);
            }
            if let RoutePlanState::Ready(plan) = plan {
                for &arm in plan.arms.iter() {
                    push(arm);
                }
                for predicate in plan.predicates.iter() {
                    if let RuntimeRoutePredicate::NominalAnyOf { first, rest } = predicate {
                        push(*first);
                        for &c in rest.iter() {
                            push(c);
                        }
                    }
                }
            }
        }
    }
}

/// One materialized implementation/dynamic mediator.
#[derive(Debug, Clone)]
pub struct RuntimeAttributeMediator {
    pub application: telos_semantic::attribute_analysis::AttributeApplicationId,
    pub range: telos_common::range::SourceRange,
    pub tier: crate::compiler::attribute_plan::MediationTier,
    pub frame: telos_semantic::attribute_context::WrapperFrame,
    pub value: Value,
    pub witness: crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec,
}

/// Effective body beneath a runtime attribute chain.
#[derive(Debug, Clone)]
pub enum RuntimeAttributeChainBody {
    Declared,
    Provided {
        application: telos_semantic::attribute_analysis::AttributeApplicationId,
        range: telos_common::range::SourceRange,
        frame: telos_semantic::attribute_context::WrapperFrame,
        value: Value,
        witness: crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec,
    },
}

/// Fully materialized chain cached on one exact MethodObject.
#[derive(Debug, Clone)]
pub struct RuntimeAttributeChain {
    pub target: telos_semantic::identity::CallableId,
    /// Declared logical argument contract for a dynamic rest arm.
    pub rest_arm_pack: Option<crate::typing::RuntimeTypeRecipe>,
    pub mediators: Box<[RuntimeAttributeMediator]>,
    pub body: RuntimeAttributeChainBody,
    pub forward_recipes: crate::modules::semantic_lowering::AttributeForwardRecipes,
}

/// Installation state of one method's frozen attribute chain.
#[derive(Debug, Clone)]
pub enum MethodAttributeChain {
    /// Static descriptors and preselected witness recipes; no runtime Values.
    Pending(std::sync::Arc<crate::modules::semantic_lowering::AttributeExecutableChainLoweringSpec>),
    /// Runtime Values materialized exactly once and rooted by this MethodObject.
    Ready(std::sync::Arc<RuntimeAttributeChain>),
}

/// Flattened runtime attribute activation plan cached on one exact MethodObject.
#[derive(Debug, Clone)]
pub struct ResolvedAttributeActivationPlan {
    pub body_method: crate::heap::ObjRef,
    pub rest_arm_pack: Option<crate::typing::RuntimeTypeRecipe>,
    pub mediators: Box<[RuntimeAttributeMediator]>,
    pub body: RuntimeAttributeChainBody,
    pub forward_recipes: crate::modules::semantic_lowering::AttributeForwardRecipes,
}

/// A callable method: its implementation, signature, and holder class.
#[derive(Debug)]
pub struct MethodObject {
    /// Whether this method is a bytecode closure or a native primitive.
    pub kind: MethodKind,
    /// The method's calling signature.
    pub signature: Signature,
    /// Handle to the class that owns this method, once bound (`None` until set).
    pub holder: Option<ClassId>,
    /// Member visibility.
    pub visibility: super::MemberVisibility,
    /// Lexical source class controlling private/protected access.
    pub access_owner: Option<ClassId>,
    /// Runtime access origin for module/package/internal visibility.
    pub origin: RuntimeAccessOrigin,
    /// Reflectable `@requires`/`@ensures` predicate metadata (U-ANNOT-CONTRACTS
    /// plan §3.5 "Contracts are reflectable", D-contract-1).
    ///
    /// Each entry is `(Symbol, Value)` — a name like `#requires_0`/`#ensures_1`
    /// (source declaration order, one counter per attribute kind) paired with
    /// the **un-woven** predicate compiled standalone as a zero-argument,
    /// receiver-shaped [`crate::heap::ClosureObject`] (`self` in slot 0, same
    /// shape as a getter's closure) — for property-testing harnesses and a
    /// future `Method>>contracts` accessor.
    ///
    /// `None` when the method carries no `@requires`/`@ensures` attributes, or
    /// when metadata retention is stripped for the active
    /// [`crate::compiler::attributes::CompileMode`]
    /// (`ExpandCtx::strip_metadata`, plan §3.6's independent metadata axis) —
    /// in the stripped case the predicate closures are never compiled in the
    /// first place, not compiled-then-discarded.
    pub contracts: Option<Vec<(Symbol, Value)>>,
    /// Attribute instances attached via `Object#__attach` (M-ATTR-ROOT,
    /// `attribute-classes.md`) — the retention store behind
    /// `Method#attributes`/`attributesOfType(_)`.
    pub attributes: Vec<Value>,
    /// Set by `Object#__freezeAttributes` once this method's member-level
    /// `@AttrName(...)` attaches have all run — further `__attach` calls are
    /// rejected (`attr.frozen`).
    pub attributes_frozen: bool,
    /// Typed route role of this method, when it is a route arm or head.
    pub route: Option<Box<MethodRoute>>,
    /// Generated typed-interception stub metadata.
    ///
    /// Present iff kind is MethodKind::ProxyStub.
    pub proxy_stub: Option<std::sync::Arc<ProxyStubRuntimeSpec>>,
    /// Exact inherited executable target for an inherited alias.
    pub inherited_alias: Option<InheritedMethodAliasRuntime>,
    /// Frozen compiler-owned attribute chain attached to this exact source
    /// callable. The plan is descriptor-only until runtime activation
    /// materializes mediator/provider values.
    ///
    /// Typed route arms retain distinct MethodObjects and therefore distinct
    /// plans even when they share one selector entry.
    pub attribute_chain: Option<MethodAttributeChain>,
    /// Cached flattened activation plan across inherited aliases and wrappers.
    pub resolved_activation_plan: Option<std::sync::Arc<ResolvedAttributeActivationPlan>>,
}

impl MethodObject {
    /// Builds a method with its complete calling signature.
    pub fn new(signature: Signature, kind: MethodKind, holder: Option<ClassId>) -> Self {
        MethodObject {
            kind,
            signature,
            holder,
            visibility: super::MemberVisibility::Public,
            access_owner: holder,
            origin: RuntimeAccessOrigin::none(),
            contracts: None,
            attributes: Vec::new(),
            attributes_frozen: false,
            route: None,
            proxy_stub: None,
            inherited_alias: None,
            attribute_chain: None,
            resolved_activation_plan: None,
        }
    }

    /// Builds an unbound method (holder `None`), typically a compiler-produced
    /// closure that is attached to its class later by `Bytecode::Method`.
    pub fn new_single(signature: Signature, kind: MethodKind) -> Self {
        Self::new(signature, kind, None)
    }

    /// Builds a holderless method whose structural selector slots are all
    /// positional. Labeled methods should pass an explicit [`Signature`].
    pub fn new_single_positional(selector: Symbol, sig_kind: SignatureKind, kind: MethodKind) -> Self {
        Self::new_single(Signature::positional(selector, sig_kind), kind)
    }

    /// Builds a native primitive method held by `holder`.
    pub fn new_primitive(signature: Signature, primitive: LegacyPrimitiveFn, holder: ClassId) -> Self {
        Self::new(signature, MethodKind::Primitive(PrimitiveFn::Legacy(primitive)), Some(holder))
    }

    /// Builds a legacy primitive method from an all-positional selector shape.
    pub fn new_positional_primitive(selector: Symbol, sig_kind: SignatureKind, primitive: LegacyPrimitiveFn, holder: ClassId) -> Self {
        Self::new_primitive(Signature::positional(selector, sig_kind), primitive, holder)
    }

    /// Builds a method using the shape-aware native ABI and explicit signature.
    pub fn new_shape_primitive(
        selector: Symbol,
        signature: Signature,
        primitive: fn(&mut VM, Value, ArgumentView) -> VmDriveResult<CallOutcome>,
        holder: ClassId,
    ) -> Self {
        debug_assert_eq!(selector, signature.selector);
        Self::new(signature, MethodKind::Primitive(PrimitiveFn::Shape(primitive)), Some(holder))
    }

    /// Returns this method's selector [`Symbol`].
    pub fn selector(&self) -> Symbol {
        self.signature.selector
    }

    /// Appends `attr` to this method's attribute-retention store.
    ///
    /// # Errors
    ///
    /// Returns `false` if [`Self::attributes_frozen`] is set.
    pub fn attach_attribute(&mut self, attr: Value) -> bool {
        if self.attributes_frozen {
            return false;
        }
        self.attributes.push(attr);
        true
    }

    /// Returns whether this method is a native primitive.
    pub fn is_primitive(&self) -> bool {
        matches!(self.kind, MethodKind::Primitive(_))
    }

    /// Returns whether this method is a bytecode closure.
    pub fn is_closure(&self) -> bool {
        matches!(self.kind, MethodKind::Closure(_))
    }

    /// Binds this method to its `holder` class handle.
    pub fn set_holder(&mut self, holder: ClassId) {
        self.holder = Some(holder);
    }

    /// Renders this method's debug form, `"<method Holder::selector>"`.
    ///
    /// # Panics
    ///
    /// Panics if the method has no holder set (an internal invariant violation).
    pub fn to_debug(&self, vm: &VM) -> String {
        let name = vm.resolve_symbol(self.signature.selector);
        let holder_name = self
            .holder
            .map_or_else(|| panic!("this shouldn't happen"), |holder| vm.heap.class(holder).name.clone());
        format!("<method {holder_name}::{name}>")
    }
}
