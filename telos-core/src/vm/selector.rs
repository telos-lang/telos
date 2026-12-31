//! Source-owned `Selector` data: construction and decoding.
//!
//! `docs/buildwork/ratified/selectors.md` makes `Selector` ordinary data
//! (`base`, `kind`, `slots`). Method dictionaries and inline caches still key on
//! interned symbols (SEL-RUNTIME-UNCHANGED); a `Selector` value is built only
//! when a selector is reified and decoded back through
//! [`telos_common::selector::Selector`], the single encoder.

use crate::error::RuntimeError;
use crate::interner::Symbol;
use crate::modules::reflection_cache::ReflectionCache;
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};
use telos_native_meta::UniverseKey;

/// Source name of the `base` component of `Selector`.
const BASE_COMPONENT: &str = "base";
/// Source name of the `kind` component of `Selector`.
const KIND_COMPONENT: &str = "kind";
/// Source name of the `slots` component of `Selector`.
const SLOTS_COMPONENT: &str = "slots";

/// The `SelectorKind` variant name for `kind`.
fn kind_variant_name(kind: &SelectorKind) -> &'static str {
    match kind {
        SelectorKind::Getter => "Getter",
        SelectorKind::Setter => "Setter",
        SelectorKind::Method => "Method",
        SelectorKind::SubscriptGet => "SubscriptGet",
        SelectorKind::SubscriptSet => "SubscriptSet",
    }
}

impl VM {
    /// Whether the active Universe has registered the `Selector` data declaration.
    #[allow(dead_code)]
    pub(crate) fn selector_declaration_registered(&self) -> bool {
        self.data_registry
            .declaration(&telos_semantic::core_surface::universe_declaration(UniverseKey::Selector))
            .is_some()
    }

    fn universe_variant_value(&mut self, owner: UniverseKey, name: &str, payload: Vec<Value>) -> Result<Value, RuntimeError> {
        let variant = ReflectionCache::universe_variant_id_with_arity(self, owner, name, payload.len())?;
        self.construct_variant_value(variant, payload)
    }

    /// Builds the `Selector` data value for an exact selector.
    pub(crate) fn selector_data_value(&mut self, selector: &Selector) -> Result<Value, RuntimeError> {
        let rooted = self.stack.len();
        let result = self.selector_data_value_rooted(selector);
        self.stack.truncate(rooted);
        result
    }

    fn selector_data_value_rooted(&mut self, selector: &Selector) -> Result<Value, RuntimeError> {
        let base = match &selector.base {
            SelectorBase::Named(name) => {
                let symbol = Value::symbol(self.get_or_intern(name));
                self.universe_variant_value(UniverseKey::SelectorBase, "Named", vec![symbol])?
            }
            SelectorBase::Subscript => self.universe_variant_value(UniverseKey::SelectorBase, "Subscript", Vec::new())?,
        };
        self.stack.push(base);
        let kind = self.universe_variant_value(UniverseKey::SelectorKind, kind_variant_name(&selector.kind), Vec::new())?;
        self.stack.push(kind);
        let mut slots = Vec::with_capacity(selector.slots.len());
        for slot in selector.slots.iter() {
            let value = match slot {
                SelectorSlot::Positional => self.universe_variant_value(UniverseKey::SelectorSlot, "Positional", Vec::new())?,
                SelectorSlot::Label(label) => {
                    let symbol = Value::symbol(self.get_or_intern(label));
                    self.universe_variant_value(UniverseKey::SelectorSlot, "Label", vec![symbol])?
                }
            };
            self.stack.push(value);
            slots.push(value);
        }
        let pack = crate::product::finish_tuple(self, slots, Vec::new()).map_err(|error| crate::product::runtime_error(self, "Selector slots", error))?;
        self.stack.push(pack);
        self.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(UniverseKey::Selector),
            [(BASE_COMPONENT, base), (KIND_COMPONENT, kind), (SLOTS_COMPONENT, pack)],
        )
    }

    /// Builds the `Selector` data value for an interned exact-selector symbol.
    pub(crate) fn selector_data_value_for_symbol(&mut self, symbol: Symbol) -> Result<Value, RuntimeError> {
        let text = self.resolve_symbol(symbol).to_string();
        let decoded = Selector::try_decode_exact(&text).map_err(|_| RuntimeError::Internal(format!("selector `{text}` is not an exact selector")))?;
        self.selector_data_value(&decoded)
    }

    /// Reads one named component of a `Selector` data value.
    fn selector_component(&self, value: Value, name: &str) -> Option<Value> {
        let owner = telos_semantic::core_surface::universe_declaration(UniverseKey::Selector);
        let declaration = self.data_registry.declaration(&owner)?;
        let data = value.as_obj().and_then(|id| self.heap.as_data(id))?;
        let descriptor = self.data_registry.descriptor(data.descriptor)?;
        if descriptor.semantic_owner != declaration.owner {
            return None;
        }
        let ordinal = declaration.components.iter().find(|candidate| candidate.local_name.as_ref() == name)?.id.index;
        self.get_data_component(value, ordinal as u32).ok()
    }

    /// Variant name and first payload of a Universe sum value.
    fn variant_name_and_payload(&self, value: Value) -> Option<(String, Option<Value>)> {
        let variant = self.runtime_variant_of(value)?;
        let name = self.adt_registry.variant_descriptor(variant)?.semantic_id.selector.name()?.to_owned();
        let payload = self.case_payload_at(value, 0).ok();
        Some((name, payload))
    }

    /// Decodes a `Selector` data value into the common exact selector.
    ///
    /// Returns `None` when `value` is not a `Selector`.
    pub fn decode_selector_value(&self, value: Value) -> Option<Selector> {
        let base_value = self.selector_component(value, BASE_COMPONENT)?;
        let kind_value = self.selector_component(value, KIND_COMPONENT)?;
        let slots_value = self.selector_component(value, SLOTS_COMPONENT)?;
        self.decode_selector_parts(base_value, kind_value, slots_value)
    }

    /// Decodes `SelectorBase`, `SelectorKind` and slot-pack values into an exact selector.
    ///
    /// Returns `None` when a component is not the expected data or the parts do
    /// not form a valid selector (slot order, kind/base fit).
    pub(crate) fn decode_selector_parts(&self, base_value: Value, kind_value: Value, slots_value: Value) -> Option<Selector> {
        let (base_name, base_payload) = self.variant_name_and_payload(base_value)?;
        let base = match base_name.as_str() {
            "Named" => SelectorBase::Named(self.resolve_symbol(base_payload?.symbol_value()?).to_string()),
            "Subscript" => SelectorBase::Subscript,
            _ => return None,
        };
        let (kind_name, _) = self.variant_name_and_payload(kind_value)?;
        let kind = match kind_name.as_str() {
            "Getter" => SelectorKind::Getter,
            "Setter" => SelectorKind::Setter,
            "Method" => SelectorKind::Method,
            "SubscriptGet" => SelectorKind::SubscriptGet,
            "SubscriptSet" => SelectorKind::SubscriptSet,
            _ => return None,
        };
        let pack = self.product_seq_view(slots_value)?;
        let mut slots = Vec::with_capacity(pack.len());
        for slot in pack.positionals() {
            let (slot_name, payload) = self.variant_name_and_payload(slot)?;
            slots.push(match slot_name.as_str() {
                "Positional" => SelectorSlot::Positional,
                "Label" => SelectorSlot::Label(self.resolve_symbol(payload?.symbol_value()?).to_string()),
                _ => return None,
            });
        }
        Selector::new(base, kind, slots.into_boxed_slice()).ok()
    }

    /// The canonical interned dictionary symbol of a `Selector` data value.
    ///
    /// The symbol is interned when absent, which cannot disturb existing keys.
    pub(crate) fn selector_value_symbol(&mut self, value: Value) -> Option<Symbol> {
        let selector = self.decode_selector_value(value)?;
        Some(self.get_or_intern(&selector.encode()))
    }
}
