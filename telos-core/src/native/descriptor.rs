//! Runtime representation of native primitive descriptors and entries.

use crate::error::VmDriveResult;
use crate::heap::ClassId;
use crate::method::{ArgumentView, CallOutcome, RestLayout, RestMode, Signature, SignatureKind};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
use telos_native_meta::{NativeModuleFunctionKey, NativeSourceSpec, NativeVisibility, PrimitiveAbi, PrimitiveSurfaceSpec};

/// Function pointer type for ordinary value-oriented primitives.
pub type PrimitiveValueFn = fn(&mut VM, &Value, &[Value]) -> VmDriveResult<Value>;

/// Function pointer type for shape-aware gateway primitives.
pub type PrimitiveShapeFn = fn(&mut VM, Value, ArgumentView) -> VmDriveResult<CallOutcome>;

/// Callable entry variant matching the primitive ABI.
#[derive(Clone, Copy, Debug)]
pub enum PrimitiveEntry {
    Value(PrimitiveValueFn),
    Shape(PrimitiveShapeFn),
}

/// Runtime descriptor contributed by native primitives.
#[derive(Clone, Copy, Debug)]
pub struct PrimitiveDescriptor {
    pub surface: &'static PrimitiveSurfaceSpec,
    pub abi: PrimitiveAbi,
    pub entry: PrimitiveEntry,
    pub source: NativeSourceSpec,
}

/// Runtime implementation registered for one exact canonical Universe module
/// function. The source declaration supplies its semantic type metadata; this
/// descriptor supplies only the executable entry and its canonical identity.
#[derive(Clone, Copy, Debug)]
pub struct ModuleFunctionPrimitiveDescriptor {
    pub key: NativeModuleFunctionKey,
    pub entry: PrimitiveEntry,
    pub source: NativeSourceSpec,
}

/// A detached primitive invoked by the selected trait witness.
#[derive(Clone, Copy, Debug)]
pub struct TraitDefaultPrimitiveDescriptor {
    pub key: telos_native_meta::NativeTraitDefaultKey,
    pub entry: PrimitiveValueFn,
    pub source: NativeSourceSpec,
}

impl ModuleFunctionPrimitiveDescriptor {
    /// Computes the runtime signature from the canonical selector.
    pub fn runtime_signature(&self, vm: &mut VM) -> Signature {
        detached_signature(vm, self.key.selector)
    }
}

pub(super) fn detached_signature(vm: &mut VM, selector_text: &str) -> Signature {
    let selector = Selector::try_decode_exact(selector_text).expect("detached primitive selector must be valid and canonical");
    let selector_symbol = vm.interner.intern(selector_text);
    let kind = match selector.kind {
        SelectorKind::Getter => SignatureKind::Getter,
        SelectorKind::Setter => SignatureKind::Setter,
        SelectorKind::Method => SignatureKind::Method(selector.slots.len() as u8),
        SelectorKind::SubscriptGet => SignatureKind::SubscriptGet(selector.slots.len() as u8),
        SelectorKind::SubscriptSet => SignatureKind::SubscriptSet(selector.slots.len() as u8),
    };
    let fixed_positionals = selector.slots.iter().filter(|slot| **slot == SelectorSlot::Positional).count();
    let setter_value = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
    let positional_arity = u8::try_from(fixed_positionals + if setter_value { 1 } else { 0 }).expect("detached primitive arity fits u8");
    Signature::new_with_arity(selector_symbol, kind, positional_arity, None)
}

impl PrimitiveDescriptor {
    /// Computes the runtime signature for this descriptor.
    pub fn runtime_signature_kind(&self) -> SignatureKind {
        let selector = Selector::try_decode_exact(self.surface.key.selector).expect("descriptor selector must be valid and canonical");

        match selector.kind {
            SelectorKind::Getter => SignatureKind::Getter,
            SelectorKind::Setter => SignatureKind::Setter,
            SelectorKind::Method => {
                let count = self.slot_count(&selector);
                SignatureKind::Method(count)
            }
            SelectorKind::SubscriptGet => {
                let count = selector.slots.len() as u8;
                SignatureKind::SubscriptGet(count)
            }
            SelectorKind::SubscriptSet => {
                let count = selector.slots.len() as u8;
                SignatureKind::SubscriptSet(count)
            }
        }
    }

    /// Builds runtime signature metadata, including the complete rest family
    /// used by shape gateways such as `Function#call(***)`.
    pub fn runtime_signature(&self, vm: &mut VM, selector: crate::interner::Symbol) -> Signature {
        let kind = self.runtime_signature_kind();
        let parsed = Selector::try_decode_exact(self.surface.key.selector).expect("descriptor selector must be valid");
        let fixed_positionals = self.fixed_positional_count(&parsed);
        let setter_value = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
        let positional_arity = fixed_positionals + u8::from(setter_value);
        if !self.surface.key.selector.contains("***") {
            return Signature::new_with_arity(selector, kind, positional_arity, None);
        }

        let marker_index = parsed.slots.len().saturating_sub(1);
        let fixed_labels = parsed.slots[..marker_index]
            .iter()
            .filter_map(|slot| match slot {
                SelectorSlot::Label(label) => Some(vm.interner.intern(label)),
                SelectorSlot::Positional => None,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Signature::new_with_arity(
            selector,
            kind,
            positional_arity,
            Some(RestLayout::new(fixed_positionals, fixed_labels, RestMode::Complete { param_index: 0 })),
        )
    }

    fn slot_count(&self, selector: &Selector) -> u8 {
        let slots = if self.surface.key.selector.contains("***") {
            &selector.slots[..selector.slots.len().saturating_sub(1)]
        } else {
            &selector.slots
        };
        slots.len() as u8
    }

    fn fixed_positional_count(&self, selector: &Selector) -> u8 {
        let slots = if self.surface.key.selector.contains("***") {
            &selector.slots[..selector.slots.len().saturating_sub(1)]
        } else {
            &selector.slots
        };
        slots.iter().filter(|slot| **slot == SelectorSlot::Positional).count() as u8
    }

    /// Computes lexical access owner for class-scoped native members.
    pub fn internal_access_owner(&self, owner_class: ClassId) -> Option<ClassId> {
        match self.surface.visibility {
            NativeVisibility::Private | NativeVisibility::Protected => Some(owner_class),
            NativeVisibility::Public | NativeVisibility::Module | NativeVisibility::Package | NativeVisibility::Internal => None,
        }
    }
}
