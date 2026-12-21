//! Architectural C01 draft: retained bilateral dispatch capability.
//!
//! This file is intentionally not wired into telos-core/src. The data shape is
//! concrete enough for review and rustfmt, while invocation is left to the
//! existing VM bilateral control machinery described by the implementation spec.

use std::sync::Arc;

use crate::chunk::{ExecutableSendSite, ExecutableTraitInvocationSpec};
use crate::interner::Symbol;
use crate::method::FrozenMethodBinding;
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeConformanceSlot, RuntimeTypeEnvironmentId};
use telos_semantic::bilateral::BilateralResultTransform;

/// One executable orientation retained by a frozen bilateral capability.
#[derive(Clone, Debug)]
pub(crate) enum FrozenBilateralCandidate {
    /// Semantic analysis proved this orientation cannot participate.
    Refuted,

    /// A proven generic/trait-selected candidate. The runtime slot already
    /// carries the frozen binding plus exact type/conformance environments.
    ProvenTrait {
        invocation: Arc<ExecutableTraitInvocationSpec>,
        slot: RuntimeConformanceSlot,
        send_site: ExecutableSendSite,
    },

    /// A statically selected non-trait binding retained exactly.
    ProvenResolved {
        binding: FrozenMethodBinding,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        send_site: ExecutableSendSite,
    },

    /// A candidate whose target depends on runtime receiver class. Resolution
    /// must consult the retained DispatchWorld rather than the VM's latest world.
    Residual { selector: Symbol, send_site: ExecutableSendSite },
}

impl FrozenBilateralCandidate {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(crate::heap::ObjRef)) {
        match self {
            Self::Refuted | Self::Residual { .. } => {}
            Self::ProvenTrait { slot, .. } => {
                for handle in slot.handles() {
                    push(handle);
                }
            }
            Self::ProvenResolved { binding, .. } => binding.trace_handles(push),
        }
    }
}

/// Immutable capability produced at one compiler-projected capture site.
///
/// The world is the behavioral authority. Candidate metadata determines how
/// each orientation is invoked inside that world.
#[derive(Clone, Debug)]
pub(crate) struct FrozenBilateralCapability {
    pub(crate) world: super::send::DispatchWorldCapture,
    pub(crate) direct_selector: Symbol,
    pub(crate) reflected_selector: Symbol,
    pub(crate) direct: FrozenBilateralCandidate,
    pub(crate) reflected: FrozenBilateralCandidate,
    pub(crate) reflected_transform: BilateralResultTransform,
}

impl FrozenBilateralCapability {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(crate::heap::ObjRef)) {
        self.world.world().trace_handles(push);
        self.direct.trace_handles(push);
        self.reflected.trace_handles(push);
    }
}

/// Compiler/runtime hand-off for one capability construction.
///
/// This is a runtime-only projection. Checker search/proof state must not be
/// copied here; only executable products already validated by semantic analysis
/// belong in the final representation.
#[derive(Clone, Debug)]
pub(crate) struct FrozenBilateralCaptureSpec {
    pub(crate) direct_selector: Symbol,
    pub(crate) reflected_selector: Symbol,
    pub(crate) direct: FrozenBilateralCaptureCandidate,
    pub(crate) reflected: FrozenBilateralCaptureCandidate,
    pub(crate) reflected_transform: BilateralResultTransform,
}

/// Recipe form before call-site environments and the current DispatchWorld have
/// been materialized.
#[derive(Clone, Debug)]
pub(crate) enum FrozenBilateralCaptureCandidate {
    Refuted,

    /// The same executable trait invocation product used by normal proven
    /// operator lowering.
    ProvenTrait {
        invocation: Arc<ExecutableTraitInvocationSpec>,
        send_site: ExecutableSendSite,
    },

    /// Statically selected exact binding whose environment is projected at the
    /// capture site.
    ProvenResolved {
        binding: FrozenMethodBinding,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        send_site: ExecutableSendSite,
    },

    Residual {
        selector: Symbol,
        send_site: ExecutableSendSite,
    },
}

/// Expected VM implementation seam.
///
/// The final implementation should live beside normal bilateral dispatch and
/// reuse extracted helpers for preference, candidate activation, private
/// unsupported-decline control, checked call boundaries, and reflected transforms.
///
/// Deliberately no fake implementation is provided here: those operations are
/// stack/control-flow sensitive and must be factored from the authoritative VM
/// path rather than reimplemented from memory.
pub(crate) trait FrozenBilateralRuntime {
    fn materialize_frozen_bilateral(&mut self, spec: &FrozenBilateralCaptureSpec) -> crate::error::PhResult<FrozenBilateralCapability>;

    fn invoke_frozen_bilateral(
        &mut self,
        capability: &FrozenBilateralCapability,
        left: crate::value::Value,
        right: crate::value::Value,
    ) -> crate::error::VmDriveResult<crate::method::CallOutcome>;
}
