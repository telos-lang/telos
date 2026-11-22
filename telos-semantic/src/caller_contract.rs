//! Caller-side send contracts for sends the checker could not bind statically.
//!
//! `docs/buildwork/ratified/typed-dispatch.md` ("The send site") requires every
//! send that can reach the Dynamic boundary to record what its *caller* knows:
//! the argument pack type `A`, the expected result type `R`, and any route type
//! arguments `G` already fixed by static typing. A terminal miss reifies that
//! contract as a `Message<Selector, A, R>` (MSG-CALLER-TYPED), so the contract is the
//! exact instantiated message type rather than a parallel encoding of it.
//!
//! The checker is the only authority for these facts. Lowering projects the
//! published [`CallerSendContract`] and never re-derives `A` or `R` from
//! runtime values.

use crate::identity::DeclarationId;
use crate::types::id::TypeId;

/// Source name of the canonical message declaration in `universe.message`.
const MESSAGE_DECLARATION_NAME: &str = "Message";

/// Returns the canonical `universe.message::Message` declaration identity.
///
/// `Message<Selector, A, R>` is a source-owned `data` declaration, not a Universe class
/// slot, so it has no `UniverseKey`.
pub fn message_declaration() -> DeclarationId {
    DeclarationId::new(crate::core_surface::identity::universe_module(&["message"]), MESSAGE_DECLARATION_NAME.into())
}

/// One caller argument in pack slot order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallerArgumentSlot {
    /// Static label of a labeled slot; `None` for a positional slot.
    pub label: Option<Box<str>>,
    /// Caller-static type. `None` records a `Dynamic` or otherwise unknown
    /// argument, which contributes `Any` to `A`.
    pub ty: Option<TypeId>,
}

/// Caller argument facts staged while an unbound application is analyzed.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct CallerArgumentSlots {
    slots: Vec<CallerArgumentSlot>,
    /// Set when an expansion or computed label makes the pack shape dynamic.
    /// Such a site has no static `A`.
    dynamic_shape: bool,
}

impl CallerArgumentSlots {
    /// Records one statically shaped argument.
    pub fn push(&mut self, label: Option<&str>, ty: Option<TypeId>) {
        self.slots.push(CallerArgumentSlot {
            label: label.map(Box::from),
            ty,
        });
    }

    /// Records an argument whose slot identity is known only at runtime.
    pub fn mark_dynamic_shape(&mut self) {
        self.dynamic_shape = true;
    }

    /// Statically shaped slots, or `None` when the pack shape is dynamic.
    pub fn static_slots(&self) -> Option<&[CallerArgumentSlot]> {
        (!self.dynamic_shape).then_some(self.slots.as_slice())
    }
}

/// Compiler-proven site contract established against the static receiver surface `S`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ProvenSendContract {
    /// Compiler-proven site argument pack type `Site::Arguments` on `S`.
    pub arguments: Option<TypeId>,
    /// Compiler-proven site result type `Site::Result` on `S`.
    pub result: Option<TypeId>,
}

/// Explicit static-versus-checked boundary classification for one send site.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CallBoundaryAnalysis {
    /// Every receiver path for this site is statically proven against `S`.
    Proven(ProvenSendContract),
    /// Dynamic or unbound send site whose runtime dispatch and return boundary
    /// must enforce `CallerSendContract`.
    Checked(CallerSendContract),
}

impl CallBoundaryAnalysis {
    pub fn proven(&self) -> Option<&ProvenSendContract> {
        match self {
            Self::Proven(contract) => Some(contract),
            Self::Checked(_) => None,
        }
    }

    pub fn checked(&self) -> Option<&CallerSendContract> {
        match self {
            Self::Proven(_) => None,
            Self::Checked(contract) => Some(contract),
        }
    }
}

/// The caller contract of one send site, published by the checker.
///
/// The message specialization, argument pack, and result type are canonical in the snapshot's type store and may mention
/// the enclosing callable's type parameters; lowering instantiates them against
/// the reified frame (REIFY-FRAME).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct CallerSendContract {
    /// `Message<Selector, A, R>` for this site. The selector index is the erased transport type;
    /// exact selector identity remains in the send-site/call-key metadata.
    pub message_type: TypeId,
    /// Caller argument pack type `A`, a complete type pack in slot order.
    pub arguments: TypeId,
    /// Expected result type `R`; `Any` when no typed consumer constrains it.
    pub result: TypeId,
}
