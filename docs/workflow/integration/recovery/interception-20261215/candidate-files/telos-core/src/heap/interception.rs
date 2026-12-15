//! GC-owned state for repeatable typed interception capabilities.
//!
//! Only the VM constructs these objects (INT-INVOCATION-INTERNAL-CONSTRUCTION):
//! every field is crate-private and the source language has no constructor.

use crate::heap::{ClassId, ObjRef};
use crate::interner::Symbol;
use crate::method::RuntimeAccessOrigin;
use crate::modules::semantic_lowering::DataConstructionLoweringSpec;
use crate::typing::RuntimeTypeRef;
use crate::value::Value;
use std::sync::Arc;

/// Immutable call state shared by an invocation and escaped continuations.
///
/// Built only by [`VM::capture_intercepted_call`](crate::vm::VM::capture_intercepted_call),
/// which selects `arm` itself and derives every arm contract from callable
/// metadata, so a value of this type is INT-SITE-ARM construction evidence.
#[derive(Clone, Debug)]
pub struct InterceptionCall {
    /// Wrapped target receiving `proceed` sends.
    pub(crate) target: Value,
    /// Exact initiating selector shared by `Site` and `Arm` (INT-SELECTOR-EXACT).
    pub(crate) selector: Symbol,
    /// Evaluated arguments in physical selector order, owned by the heap.
    pub(crate) arguments: Box<[Value]>,
    /// Call `G`, fixed before arm selection and shared by `Site` and `Arm`.
    pub(crate) type_arguments: Box<[RuntimeTypeRef]>,
    /// Selected executable arm for identity/ordinary capture. Nonidentity
    /// capture retains declared-arm keys and does not select a live source body.
    pub(crate) arm: Option<ObjRef>,
    /// Evaluated values belong to the exposed pack and cannot be resumed as A.
    pub(crate) requires_lowering: bool,
    /// Closed nonidentity map retained from certified proxy construction.
    pub(crate) argument_map: Option<RuntimeTypeRef>,
    /// `Arm::Arguments` by physical slot; `None` lanes are entry-checked only.
    pub(crate) argument_types: Box<[Option<RuntimeTypeRef>]>,
    /// `Arm::Result`. At a proven site it refines `Site::Result`; at a checked
    /// site no such fact exists (INT-CHECKED-SITE-RESULT).
    pub(crate) result_type: RuntimeTypeRef,
    /// Exposed surface `S`; `forward(to:)` targets must satisfy it.
    pub(crate) surface: RuntimeTypeRef,
    /// Ground `Site` key: caller pack and caller result.
    pub(crate) site_key: RuntimeTypeRef,
    /// Ground `Arm` key: selected-arm lanes and `Arm::Result`; `Intercepted<S>`.
    /// For a transforming proxy this is the source arm `ExposedArm::Source`,
    /// which Proceed retains (XFORM-PROCEED-SOURCE).
    pub(crate) arm_key: RuntimeTypeRef,
    /// Ground `ExposedArm` key of a transforming proxy: the selected arm of
    /// the admitted exposed route set, whose `MappedArmOf::Source` is
    /// `arm_key` (XFORM-ARM-EXPOSED). `None` for a plain interception.
    pub(crate) exposed_arm_key: Option<RuntimeTypeRef>,
    /// `ExposedArm::Result = FR<ExposedArm::Source::Result>` of a
    /// transforming proxy; the handler result authority. `None` for a plain
    /// interception, whose authority is `result_type`.
    pub(crate) exposed_result: Option<RuntimeTypeRef>,
    /// Caller `Message<A, R>` recipe, closed before the capability escapes.
    /// `None` at a proven site, whose Site is the declared contract of `S`'s
    /// route under the fixed `G`.
    pub(crate) site_contract: Option<Arc<DataConstructionLoweringSpec>>,
    /// `Site::Result`, the caller-visible result contract.
    pub(crate) site_result: RuntimeTypeRef,
    /// Whether the initiating site was proven or a checked boundary.
    pub(crate) site_mode: InterceptionSiteMode,
    /// Lexical module of the initiating checked send, captured before handler
    /// execution changes the active frame. `None` for sites with no module
    /// viewer or when no checked boundary exists.
    pub(crate) site_viewer_module: Option<ObjRef>,
    /// Invocation identity, unique within one VM.
    pub(crate) id: u64,
    /// Token of the Proceed activation whose target send reached this
    /// interception, when it is nested inside another handler's continuation.
    pub(crate) parent_continuation: Option<ContinuationToken>,
    /// Captured lexical authority class for every fresh target send.
    pub(crate) access_class: Option<ClassId>,
    /// Captured lexical authority origin for every fresh target send.
    pub(crate) access_origin: RuntimeAccessOrigin,
}

/// How the initiating send site relates `Arm::Result` to `Site::Result`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterceptionSiteMode {
    /// A statically bound send against `S` (`Site |= Call<S>`): the selected
    /// arm's result refines the Site result, so delivery needs no outer check
    /// (INT-PROVEN-SITE-RESULT).
    Proven,
    /// A Dynamic or Message boundary send: the Site keeps the caller's result
    /// contract and the final value is checked against it after the handler
    /// returns (INT-CHECKED-SITE-RESULT).
    Checked,
}

/// Runtime-private payload. No stack indices survive an intercepted activation.
#[derive(Clone, Debug)]
pub enum InterceptionPayload {
    /// Handler-facing `Invocation<S, Site, Arm>`.
    Invocation {
        /// Shared captured call.
        call: Arc<InterceptionCall>,
        /// True only for the hidden source invocation of nonidentity mapping.
        source_view: bool,
        /// Lazily materialized caller message (INT-MESSAGE-LAZY).
        message: Option<Value>,
    },
    /// Escaping, repeatable `Proceed<S, Arm>` (INT-PROCEED-REPEATABLE).
    Proceed {
        /// Shared captured call.
        call: Arc<InterceptionCall>,
        /// Persistent world dependency of this escaped continuation. The VM
        /// registry holds it weakly, so collecting the `Proceed` releases it.
        lease: Arc<ContinuationLease>,
    },
}

/// Correlation token of one Proceed activation.
///
/// Every `proceed`, `forward` and continuation call starts a fresh live
/// target send and gets a new token; an interception reached by that send
/// records it as its parent, so nested handler entries correlate with the
/// continuation that caused them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ContinuationToken {
    /// Display sequence of the fiber that ran the activation.
    pub fiber_seq: u32,
    /// Frame depth at which the activation started.
    pub frame_index: u32,
    /// Dispatch-world generation the activation's target send observed.
    pub generation: u64,
    /// Activation ordinal, unique within one VM.
    pub ordinal: u64,
}

/// Declared-arm contract an escaped `Proceed` relies on (persistent proof
/// dependency, worlds.md section 3).
///
/// Every later activation reselects in the target's class under the fixed `G`
/// and must stay within `result`. Publication that would install, for the
/// same exact selector or an admitting rest declaration on that class or
/// an ancestor, an arm whose declared result
/// does not refine `result` is refused while the lease is alive
/// (WORLD-PROOF-STABLE).
#[derive(Debug)]
pub struct ContinuationLease {
    /// Runtime class of the hidden target at acquisition.
    pub(crate) target_class: ClassId,
    /// Exact selector of the retained arm.
    pub(crate) selector: Symbol,
    /// Fixed `G` of the retained arm.
    pub(crate) type_arguments: Box<[RuntimeTypeRef]>,
    /// Physical arity of the selector.
    pub(crate) arity: usize,
    /// Retained `Arm::Result` bound.
    pub(crate) result: RuntimeTypeRef,
}

/// Identity-bearing source-owned Invocation or Proceed object.
#[derive(Clone, Debug)]
pub struct InterceptionObject {
    /// Source-owned capability class (`Invocation` or `Proceed`).
    pub class: ClassId,
    /// Ground type indices: `[S, Site, Arm]` for `Invocation`, `[S, Arm]` for
    /// `Proceed` (INT-REIFIED). The capability is invariant in each.
    pub(crate) indices: Box<[RuntimeTypeRef]>,
    pub(crate) payload: InterceptionPayload,
}

impl InterceptionObject {
    /// The capability's exact applied runtime type.
    pub(crate) fn exact_type(&self, context: &mut crate::typing::TypingContextData) -> RuntimeTypeRef {
        let origin = crate::typing::inspect::nominal_overlay(context, self.class);
        context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: self
                .indices
                .iter()
                .map(|index| crate::typing::overlay::RuntimeStaticArgument::Term(*index))
                .collect(),
        })
    }
}
