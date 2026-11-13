//! GC-owned state for repeatable typed interception capabilities.
//!
//! Only the VM constructs these objects (INT-INVOCATION-INTERNAL-CONSTRUCTION):
//! every field is crate-private and the source language has no constructor.

use std::sync::Arc;
use crate::heap::{ClassId, ObjRef};
use crate::interner::Symbol;
use crate::method::RuntimeAccessOrigin;
use crate::modules::semantic_lowering::DataConstructionLoweringSpec;
use crate::typing::RuntimeTypeRef;
use crate::value::Value;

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
    /// Exact arm the VM selected for the evaluated arguments.
    pub(crate) arm: ObjRef,
    /// `Arm::Arguments` by physical slot; `None` lanes are entry-checked only.
    pub(crate) argument_types: Box<[Option<RuntimeTypeRef>]>,
    /// `Arm::Result`, proved to refine the caller's `Site::Result`.
    pub(crate) result_type: RuntimeTypeRef,
    /// Exposed surface `S`; `forward(to:)` targets must satisfy it.
    pub(crate) surface: Option<RuntimeTypeRef>,
    /// Caller `Message<A, R>` recipe, closed before the capability escapes.
    pub(crate) site_contract: Arc<DataConstructionLoweringSpec>,
    /// Captured lexical authority class for every fresh target send.
    pub(crate) access_class: Option<ClassId>,
    /// Captured lexical authority origin for every fresh target send.
    pub(crate) access_origin: RuntimeAccessOrigin,
}

/// Runtime-private payload. No stack indices survive an intercepted activation.
#[derive(Clone, Debug)]
pub enum InterceptionPayload {
    /// Handler-facing `Invocation<S, Site, Arm>`.
    Invocation {
        /// Shared captured call.
        call: Arc<InterceptionCall>,
        /// Lazily materialized caller message (INT-MESSAGE-LAZY).
        message: Option<Value>,
    },
    /// Escaping, repeatable `Proceed<S, Arm>` (INT-PROCEED-REPEATABLE).
    Proceed {
        /// Shared captured call.
        call: Arc<InterceptionCall>,
    },
}

/// Identity-bearing source-owned Invocation or Proceed object.
#[derive(Clone, Debug)]
pub struct InterceptionObject {
    /// Source-owned capability class (`Invocation` or `Proceed`).
    pub class: ClassId,
    pub(crate) payload: InterceptionPayload,
}
