//! Reification of a send as the data-based `Message<TSel, A, R>`.
//!
//! `docs/buildwork/ratified/typed-dispatch.md` makes `Message<TSel, A, R>` the only
//! message representation. A message is built only when one is needed (a
//! terminal miss today) and is indexed by its *caller's* types
//! (MSG-CALLER-TYPED): `A` and `R` come from the caller contract the checker
//! published for the send site, never from the runtime values.
//!
//! A send with no published contract (a native-initiated send, a dynamically
//! shaped pack, or a chunk materialized from an artifact) reifies the
//! unparameterized message, whose `A` and `R` read back as `Any`.

use crate::error::RuntimeError;
use crate::interner::Symbol;
use crate::method::decode_selector;
use crate::modules::semantic_lowering::DataConstructionLoweringSpec;
use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr};
use crate::value::Value;
use crate::vm::VM;

/// Source name of the `selector` component of `Message<TSel, A, R>`.
pub(crate) const MESSAGE_SELECTOR_COMPONENT: &str = "selector";
/// Source name of the fixed route generic arguments component.
pub(crate) const MESSAGE_TYPE_ARGUMENTS_COMPONENT: &str = "typeArguments";
/// Source name of the `arguments` component of `Message<TSel, A, R>`.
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

    /// Reifies the send of `selector` with `args` as a `Message<TSel, A, R>`.
    ///
    /// `contract` is the send site's caller contract; it fixes the exact
    /// reified `A` and `R`. The message selector is always the exact operation
    /// sent (MSG-SELECTOR-EXACT).
    pub(crate) fn reify_message(&mut self, selector: Symbol, args: &[Value], contract: Option<&DataConstructionLoweringSpec>) -> Result<Value, RuntimeError> {
        let rooted = self.stack.len();
        let result = self.reify_message_rooted(selector, args, contract);
        self.stack.truncate(rooted);
        result
    }

    fn reify_message_rooted(&mut self, selector: Symbol, args: &[Value], contract: Option<&DataConstructionLoweringSpec>) -> Result<Value, RuntimeError> {
        self.reify_message_parts(selector, args, Value::unit(), contract)
    }

    /// Reifies fixed route arguments while retaining the initiating caller contract.
    pub(crate) fn reify_message_parts(
        &mut self,
        selector: Symbol,
        args: &[Value],
        type_arguments: Value,
        contract: Option<&DataConstructionLoweringSpec>,
    ) -> Result<Value, RuntimeError> {
        let selector_value = self.selector_value(selector)?;
        self.stack.push(selector_value);
        let arguments = self.message_argument_pack(selector, args)?;
        self.stack.push(arguments);
        self.stack.push(type_arguments);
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
    /// `Message<TSel, A, R>` is generic, so its declaration registers no fixed
    /// descriptor. A send without a caller contract has no `A` or `R` to
    /// reify; its descriptor is interned against the unapplied nominal, which
    /// the message natives read back as `A = Any` slots and `R = Any`.
    pub(crate) fn construct_unparameterized_message(&mut self, fields: [(&str, Value); 3]) -> Result<Value, RuntimeError> {
        let owner = telos_semantic::caller_contract::message_declaration();
        let declaration = self
            .data_registry
            .declaration(&owner)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("`Message` data declaration is not registered".into()))?;
        let exact_type = crate::typing::inspect::nominal_overlay(&mut self.runtime_typing_context, declaration.behavior_class);
        self.construct_message_with_exact_type(exact_type, fields)
    }

    /// Constructs a `Message<TSel, A, R>` with a caller-supplied or native-reified exact type.
    pub(crate) fn construct_message_with_exact_type(
        &mut self,
        exact_type: crate::typing::RuntimeTypeRef,
        fields: [(&str, Value); 3],
    ) -> Result<Value, RuntimeError> {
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

    /// Builds the first-class `Selector` data for an interned exact selector.
    pub(crate) fn selector_value(&mut self, selector: Symbol) -> Result<Value, RuntimeError> {
        self.selector_data_value_for_symbol(selector)
    }

    /// Builds the argument pack `A` value in selector slot order.
    ///
    /// Labels come from the selector's slots. A setter's assigned value has no
    /// slot and stays the final positional entry (MSG-ASSIGNED-IN-PACK).
    pub(crate) fn message_argument_pack(&mut self, selector: Symbol, args: &[Value]) -> Result<Value, RuntimeError> {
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
        crate::product::finish_tuple(self, positionals, labeled).map_err(|error| crate::product::runtime_error(self, "Message arguments", error))
    }

    /// Returns the exact `(TSel, A, R)` runtime type arguments of a typed
    /// `Message<TSel, A, R>`.
    ///
    /// `Ok(None)` denotes the deliberately unparameterized message used when
    /// no caller contract was published; by contract its generic arguments
    /// read back as erased selector/argument/result types. Any other malformed specialization is an internal
    /// error rather than an invitation to infer types from runtime values.
    pub(crate) fn message_runtime_type_arguments(
        &mut self,
        message: Value,
    ) -> Result<Option<(crate::typing::RuntimeTypeRef, crate::typing::RuntimeTypeRef, crate::typing::RuntimeTypeRef)>, RuntimeError> {
        use crate::typing::RuntimeTypeRef;
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};
        use telos_type_meta::type_node::{StaticArgumentRef, TypeNode};

        let owner = telos_semantic::caller_contract::message_declaration();
        let behavior = self
            .data_registry
            .declaration(&owner)
            .map(|declaration| declaration.behavior_class)
            .ok_or_else(|| RuntimeError::Internal("`Message` data declaration is not registered".into()))?;
        let exact = crate::typing::reify::runtime_type_of_value(self, message);

        match exact {
            RuntimeTypeRef::Base { pool, node } => {
                let loaded = self
                    .typing_registry
                    .get_pool(pool)
                    .ok_or_else(|| RuntimeError::Internal("Message runtime type metadata pool is not loaded".into()))?;
                let form = loaded
                    .bundle
                    .types
                    .get(node.0 as usize)
                    .map(|entry| entry.form.clone())
                    .ok_or_else(|| RuntimeError::Internal("Message runtime type metadata node is missing".into()))?;
                match form {
                    TypeNode::Nominal { declaration } => {
                        if self.typing_registry.resolve_nominal(&declaration) != Some(behavior) {
                            return Err(RuntimeError::Type {
                                expected: "Message",
                                found: message.type_name(),
                            });
                        }
                        Ok(None)
                    }
                    TypeNode::Applied { origin, arguments } => {
                        let origin = loaded
                            .bundle
                            .types
                            .get(origin.0 as usize)
                            .map(|entry| entry.form.clone())
                            .ok_or_else(|| RuntimeError::Internal("Message applied origin metadata is missing".into()))?;
                        let TypeNode::Nominal { declaration } = origin else {
                            return Err(RuntimeError::Internal("Message specialization does not have a nominal origin".into()));
                        };
                        if self.typing_registry.resolve_nominal(&declaration) != Some(behavior) {
                            return Err(RuntimeError::Type {
                                expected: "Message",
                                found: message.type_name(),
                            });
                        }
                        let [
                            StaticArgumentRef::Term(selector),
                            StaticArgumentRef::Term(arguments),
                            StaticArgumentRef::Term(result),
                        ] = arguments.as_ref()
                        else {
                            return Err(RuntimeError::Internal(
                                "Message specialization does not retain exact TSel/A/R type terms".into(),
                            ));
                        };
                        Ok(Some((
                            RuntimeTypeRef::Base { pool, node: *selector },
                            RuntimeTypeRef::Base { pool, node: *arguments },
                            RuntimeTypeRef::Base { pool, node: *result },
                        )))
                    }
                    _ => Err(RuntimeError::Type {
                        expected: "Message",
                        found: message.type_name(),
                    }),
                }
            }
            RuntimeTypeRef::Overlay(id) => {
                let form = self
                    .runtime_typing_context
                    .overlay
                    .type_node(id)
                    .cloned()
                    .ok_or_else(|| RuntimeError::Internal("Message runtime overlay type is missing".into()))?;
                match form {
                    RuntimeOverlayTypeNode::Nominal { class } if class == behavior => Ok(None),
                    RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                        let origin_class = match origin {
                            RuntimeTypeRef::Overlay(origin) => match self.runtime_typing_context.overlay.type_node(origin) {
                                Some(RuntimeOverlayTypeNode::Nominal { class }) => Some(*class),
                                _ => None,
                            },
                            RuntimeTypeRef::Base { pool, node } => self
                                .typing_registry
                                .get_pool(pool)
                                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                                .and_then(|entry| match &entry.form {
                                    TypeNode::Nominal { declaration } => self.typing_registry.resolve_nominal(declaration),
                                    _ => None,
                                }),
                        };
                        if origin_class != Some(behavior) {
                            return Err(RuntimeError::Type {
                                expected: "Message",
                                found: message.type_name(),
                            });
                        }
                        let [
                            RuntimeStaticArgument::Term(selector),
                            RuntimeStaticArgument::Term(arguments),
                            RuntimeStaticArgument::Term(result),
                        ] = arguments.as_ref()
                        else {
                            return Err(RuntimeError::Internal(
                                "Message overlay specialization does not retain exact TSel/A/R type terms".into(),
                            ));
                        };
                        Ok(Some((*selector, *arguments, *result)))
                    }
                    _ => Err(RuntimeError::Type {
                        expected: "Message",
                        found: message.type_name(),
                    }),
                }
            }
        }
    }

    /// Projects the already-fixed route G, if any. The ordinary source
    /// factory always initializes this component to an empty Pack.
    pub(crate) fn message_fixed_generics(&mut self, message: Value) -> Result<Option<Vec<crate::typing::RuntimeTypeRef>>, RuntimeError> {
        let pack = self
            .message_component(message, MESSAGE_TYPE_ARGUMENTS_COMPONENT)
            .ok_or_else(|| RuntimeError::Type {
                expected: "Message",
                found: message.type_name(),
            })?;
        let view = self
            .product_seq_view(pack)
            .ok_or_else(|| RuntimeError::Internal("Message.typeArguments is not a Tuple or Pack".into()))?;
        if view.labeled_len() != 0 {
            return Err(RuntimeError::Internal("Message.typeArguments has labeled values".into()));
        }
        let descriptors = view.positionals();
        if descriptors.is_empty() {
            return Ok(None);
        }
        let fixed = descriptors
            .into_iter()
            .map(|descriptor| {
                crate::typing::descriptor_project::project_type_descriptor(self, descriptor)
                    .map_err(|error| RuntimeError::Message(format!("Message fixed generic argument cannot be projected: {error}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(fixed))
    }

    /// Reconstructs the VM's physical invocation window from a reified
    /// `Message<TSel, A, R>`.
    ///
    /// The message Pack stores structural positionals in its positional lane
    /// and labeled arguments by label. A Setter/SubscriptSet assigned value is
    /// the final positional entry. The returned vector is normalized to the
    /// invocation layout expected by direct captured-method activation:
    /// positionals, then labeled values in selector order, then setter RHS.
    pub(crate) fn message_physical_invocation(&mut self, message: Value) -> Result<(Symbol, Vec<Value>), RuntimeError> {
        let selector = self.message_selector_symbol(message).ok_or_else(|| RuntimeError::Type {
            expected: "Message",
            found: message.type_name(),
        })?;
        let arguments = self.message_component(message, MESSAGE_ARGUMENTS_COMPONENT).ok_or_else(|| RuntimeError::Type {
            expected: "Message",
            found: message.type_name(),
        })?;
        let (_, slots, kind) = decode_selector(self.resolve_symbol(selector));
        let structural_positionals = slots.iter().filter(|slot| slot.is_none()).count();
        let labels = slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|label| self.interner.intern(label))
            .collect::<Vec<_>>();
        let setter_value = matches!(kind, crate::method::SignatureKind::Setter | crate::method::SignatureKind::SubscriptSet(_));

        let view = self
            .product_seq_view(arguments)
            .ok_or_else(|| RuntimeError::Internal("Message.arguments is not a structural Tuple or Pack".into()))?;
        let expected_positionals = structural_positionals + usize::from(setter_value);
        if view.positional_len() != expected_positionals || view.labeled_len() != labels.len() {
            return Err(RuntimeError::Internal(format!(
                "Message argument Pack disagrees with selector {}: expected {expected_positionals} positional and {} labeled values, found {} and {}",
                self.resolve_symbol(selector),
                labels.len(),
                view.positional_len(),
                view.labeled_len(),
            )));
        }

        let mut physical = Vec::with_capacity(expected_positionals + labels.len());
        for index in 0..structural_positionals {
            physical.push(
                view.get_positional(index)
                    .ok_or_else(|| RuntimeError::Internal("Message positional argument is absent".into()))?,
            );
        }
        for label in labels {
            physical.push(
                view.get_by_label(label)
                    .ok_or_else(|| RuntimeError::Internal(format!("Message is missing labeled argument `{}`", self.resolve_symbol(label))))?,
            );
        }
        if setter_value {
            physical.push(
                view.get_positional(structural_positionals)
                    .ok_or_else(|| RuntimeError::Internal("Message setter assigned value is absent".into()))?,
            );
        }

        // Reuse the shared selector/layout validator so Message invocation and
        // ordinary dynamic sends agree on structural lane semantics.
        self.invocation_layout_for_selector(selector, physical.len())?;
        Ok((selector, physical))
    }

    /// Reads the named component of a reified `Message<TSel, A, R>`.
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

    /// The exact selector symbol carried by a reified `Message<TSel, A, R>`.
    pub(crate) fn message_selector_symbol(&mut self, message: Value) -> Option<Symbol> {
        let selector = self.message_component(message, MESSAGE_SELECTOR_COMPONENT)?;
        self.selector_value_symbol(selector)
    }
}
