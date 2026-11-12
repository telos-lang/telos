//! Reification of a send as the data-based `Message<A, R>`.
//!
//! `docs/buildwork/ratified/typed-dispatch.md` makes `Message<A, R>` the only
//! message representation. A message is built only when one is needed (a
//! terminal miss today) and is indexed by its *caller's* types
//! (MSG-CALLER-TYPED): `A` and `R` come from the caller contract the checker
//! published for the send site, never from the runtime values.
//!
//! A send with no published contract (a native-initiated send, a dynamically
//! shaped pack, or a chunk materialized from an artifact) reifies the
//! unparameterized message, whose `A` and `R` read back as `Any`.

use crate::error::RuntimeError;
use crate::heap::Object;
use crate::heap::selector::SelectorObject;
use crate::interner::Symbol;
use crate::method::decode_selector;
use crate::modules::semantic_lowering::DataConstructionLoweringSpec;
use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr};
use crate::value::Value;
use crate::vm::VM;

/// Source name of the `selector` component of `Message<A, R>`.
pub(crate) const MESSAGE_SELECTOR_COMPONENT: &str = "selector";
/// Source name of the `typeArguments` component of `Message<A, R>`.
pub(crate) const MESSAGE_TYPE_ARGUMENTS_COMPONENT: &str = "typeArguments";
/// Source name of the `arguments` component of `Message<A, R>`.
pub(crate) const MESSAGE_ARGUMENTS_COMPONENT: &str = "arguments";

impl VM {
    /// Whether the active Universe has registered the `Message` data declaration.
    ///
    /// It is absent in a kernel-only VM and before `universe.message` loads.
    pub(crate) fn message_declaration_registered(&self) -> bool {
        self.data_registry
            .declaration(&telos_semantic::caller_contract::message_declaration())
            .is_some()
    }

    /// Reifies the send of `selector` with `args` as a `Message<A, R>`.
    ///
    /// `contract` is the send site's caller contract; it fixes the exact
    /// reified `A` and `R`. The message selector is always the exact operation
    /// sent (MSG-SELECTOR-EXACT) and `typeArguments` is empty, because a
    /// terminal miss found no entry from which to fix route generics
    /// (MSG-G-STATE).
    pub(crate) fn reify_message(&mut self, selector: Symbol, args: &[Value], contract: Option<&DataConstructionLoweringSpec>) -> Result<Value, RuntimeError> {
        let rooted = self.stack.len();
        let result = self.reify_message_rooted(selector, args, contract);
        self.stack.truncate(rooted);
        result
    }

    fn reify_message_rooted(&mut self, selector: Symbol, args: &[Value], contract: Option<&DataConstructionLoweringSpec>) -> Result<Value, RuntimeError> {
        let selector_value = self.selector_value(selector)?;
        self.stack.push(selector_value);
        let arguments = self.message_argument_pack(selector, args)?;
        self.stack.push(arguments);
        let type_arguments = Value::empty_pack();
        match contract {
            Some(contract) => self.construct_data_from_spec(contract, vec![selector_value, type_arguments, arguments]),
            None => self.construct_unparameterized_message([
                (MESSAGE_SELECTOR_COMPONENT, selector_value),
                (MESSAGE_TYPE_ARGUMENTS_COMPONENT, type_arguments),
                (MESSAGE_ARGUMENTS_COMPONENT, arguments),
            ]),
        }
    }

    /// Constructs a message whose exact type is the bare `Message` nominal.
    ///
    /// `Message<A, R>` is generic, so its declaration registers no fixed
    /// descriptor. A send without a caller contract has no `A` or `R` to
    /// reify; its descriptor is interned against the unapplied nominal, which
    /// the message natives read back as `A = Any` slots and `R = Any`.
    fn construct_unparameterized_message(&mut self, fields: [(&str, Value); 3]) -> Result<Value, RuntimeError> {
        let owner = telos_semantic::caller_contract::message_declaration();
        let declaration = self
            .data_registry
            .declaration(&owner)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("`Message` data declaration is not registered".into()))?;
        if declaration.components.len() != fields.len() {
            return Err(RuntimeError::Internal("`Message` data declaration does not have three components".into()));
        }
        let mut components = vec![Value::nil(); fields.len()];
        for (name, value) in fields {
            let ordinal = declaration
                .components
                .iter()
                .find(|component| component.local_name.as_ref() == name)
                .map(|component| component.id.index as usize)
                .filter(|ordinal| *ordinal < components.len())
                .ok_or_else(|| RuntimeError::Internal(format!("`Message` data declaration has no `{name}` component")))?;
            components[ordinal] = value;
        }
        let exact_type = crate::typing::inspect::nominal_overlay(&mut self.runtime_typing_context, declaration.behavior_class);
        let layout = ProductLayoutSpec::new(
            (0..components.len())
                .map(|logical_index| ProductComponentSpec {
                    logical_index: logical_index as u32,
                    repr: ProductSlotRepr::Value,
                })
                .collect(),
        )
        .build_layout()
        .map_err(|error| RuntimeError::Internal(error.into()))?;
        let layout = self.heap.product_layouts.register(layout);
        let descriptor = self
            .data_registry
            .intern_exact_with_component_slots(
                crate::data::RuntimeDataSpecialization {
                    semantic_owner: owner,
                    behavior_class: declaration.behavior_class,
                    exact_type,
                    layout,
                    component_slots: Some((0..components.len() as u32).collect()),
                },
                &self.runtime_typing_context,
                &self.typing_registry,
            )
            .map_err(|message| RuntimeError::Internal(message.into()))?;
        self.construct_data_value(descriptor, components)
    }

    /// Allocates the first-class `Selector` for an interned exact selector.
    fn selector_value(&mut self, selector: Symbol) -> Result<Value, RuntimeError> {
        let text = self.resolve_symbol(selector).to_string();
        let decoded = telos_common::selector::Selector::try_decode_exact(&text)
            .map_err(|_| RuntimeError::Internal(format!("sent selector `{text}` is not an exact selector")))?;
        let object = SelectorObject {
            selector: decoded,
            symbol: selector,
        };
        Ok(Value::obj(self.heap.alloc(Object::Selector(Box::new(object)))))
    }

    /// Builds the argument pack `A` value in selector slot order.
    ///
    /// Labels come from the selector's slots. A setter's assigned value has no
    /// slot and stays the final positional entry (MSG-ASSIGNED-IN-PACK).
    fn message_argument_pack(&mut self, selector: Symbol, args: &[Value]) -> Result<Value, RuntimeError> {
        let (_, slots, _) = decode_selector(self.resolve_symbol(selector));
        let mut positionals = Vec::with_capacity(args.len());
        let mut labeled = Vec::new();
        for (index, &argument) in args.iter().enumerate() {
            match slots.get(index).and_then(|slot| slot.as_deref()) {
                Some(label) => {
                    let label = self.interner.intern(label);
                    labeled.push((label, argument));
                }
                None => positionals.push(argument),
            }
        }
        crate::product::finish_pack(self, positionals, labeled).map_err(|error| crate::product::runtime_error(self, "Message arguments", error))
    }

    /// Reads the named component of a reified `Message<A, R>`.
    ///
    /// Returns `None` when `message` is not an instance of the registered
    /// `Message` data declaration.
    pub(crate) fn message_component(&self, message: Value, component: &str) -> Option<Value> {
        let owner = telos_semantic::caller_contract::message_declaration();
        let declaration = self.data_registry.declaration(&owner)?;
        let data = message.as_obj().and_then(|id| self.heap.as_data(id))?;
        let descriptor = self.data_registry.descriptor(data.descriptor)?;
        if descriptor.semantic_owner != declaration.owner {
            return None;
        }
        // `get_data_component` takes the declaration component ordinal and maps
        // it through the specialization's own slot table.
        let ordinal = declaration
            .components
            .iter()
            .find(|candidate| candidate.local_name.as_ref() == component)?
            .id
            .index;
        self.get_data_component(message, ordinal as u32).ok()
    }

    /// The exact selector symbol carried by a reified `Message<A, R>`.
    pub(crate) fn message_selector_symbol(&self, message: Value) -> Option<Symbol> {
        let selector = self.message_component(message, MESSAGE_SELECTOR_COMPONENT)?;
        selector.as_obj().and_then(|id| self.heap.as_selector(id)).map(|selector| selector.symbol)
    }
}
