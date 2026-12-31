//! VM execution and registration support for ADTs and variants (Part 4 & Part 5 primitives).

use crate::adt::{CaseDiscriminant, RuntimeSumSpecializationId, RuntimeVariantId, RuntimeVariantShape};
use crate::error::RuntimeError;
use crate::heap::{ClassId, ObjRef, Object};
use crate::modules::semantic_lowering::EnumLoweringSpec;
use crate::value::Value;
use crate::vm::VM;
use std::collections::BTreeMap;
use telos_modules::DeclarationId;
use telos_semantic::core_surface::CoreDeclarationIds;
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::VariantId;

struct RuntimeEnumClassBinding {
    root: ClassId,
    variants: BTreeMap<VariantId, ClassId>,
}

impl VM {
    /// Reifies a runtime type handle as the descriptor value carried in
    /// structured bottom-intrinsic errors. Nominal forms resolve to their class.
    fn reify_error_type_descriptor(&mut self, handle: crate::typing::RuntimeTypeRef) -> crate::error::PhResult<Value> {
        let class_name = match handle {
            crate::typing::RuntimeTypeRef::Overlay(id) => match self.runtime_typing_context.overlay.type_node(id) {
                Some(crate::typing::overlay::RuntimeOverlayTypeNode::Applied { .. }) => "AppliedType",
                Some(crate::typing::overlay::RuntimeOverlayTypeNode::Union(_)) => "UnionType",
                _ => "TypeDescriptor",
            },
            crate::typing::RuntimeTypeRef::Base { pool, node } => match self
                .typing_registry
                .get_pool(pool)
                .and_then(|pool| pool.bundle.types.get(node.0 as usize))
                .map(|entry| &entry.form)
            {
                Some(telos_type_meta::type_node::TypeNode::Applied { .. }) => "AppliedType",
                Some(telos_type_meta::type_node::TypeNode::Union(_)) => "UnionType",
                _ => "TypeDescriptor",
            },
        };
        let descriptor_class = self
            .universe
            .typing_classes
            .get(class_name)
            .ok_or_else(|| RuntimeError::Internal(format!("missing {class_name} runtime class")))?;
        crate::typing::reify::reify_runtime_type_form(
            &mut self.runtime_typing_context,
            handle,
            &self.typing_registry,
            &mut self.heap,
            descriptor_class,
        )
    }

    /// Allocates the guest `Selector` value for an encoded selector symbol.
    fn selector_error_value(&mut self, selector: crate::interner::Symbol) -> crate::error::PhResult<Value> {
        Ok(self.selector_data_value_for_symbol(selector)?)
    }

    /// Human-readable selector text for native diagnostics. Never sends guest messages.
    fn selector_display(&self, selector: crate::interner::Symbol) -> String {
        let text = self.resolve_symbol(selector);
        telos_common::selector::Selector::try_decode_exact(text)
            .map(|parsed| parsed.to_string())
            .unwrap_or_else(|_| text.to_owned())
    }

    /// Wraps a constructed structured error as the ordinary raise envelope.
    ///
    /// The rendering is produced natively from the payload identity. No guest
    /// `message` send runs, so a user-overridable `message` can neither fail nor
    /// re-enter guest code during error construction.
    pub(crate) fn raise_structured(error: Value, rendered: String) -> RuntimeError {
        RuntimeError::Raise {
            error,
            rendered,
            traceback: None,
            help: None,
        }
    }

    /// Constructs the surface error for an ordinary member refusal.
    ///
    /// `receiver` is the executing member's lexical receiver, `selector` the
    /// executing member selector. Every intermediate value is rooted on the VM
    /// stack across each allocation.
    pub(crate) fn unsupported_member_error(&mut self, receiver: Value, selector: crate::interner::Symbol) -> crate::error::PhResult<RuntimeError> {
        let variant = self.unsupported_variant(true)?;
        let original_len = self.stack.len();
        self.stack.push(receiver);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let handle = crate::typing::reify::runtime_type_of_value(self, receiver);
            let descriptor = self.reify_error_type_descriptor(handle)?;
            self.stack.push(descriptor);
            let selector_value = self.selector_error_value(selector)?;
            self.stack.push(selector_value);
            let error = self.construct_variant_value(variant, vec![descriptor, selector_value])?;
            self.stack.push(error);
            let rendered = format!(
                "{} does not support {}",
                self.heap.class(receiver.class(self)).name,
                self.selector_display(selector)
            );
            Ok(Self::raise_structured(error, rendered))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Constructs `Unsupported::Operands` after bilateral exhaustion.
    ///
    /// `left` and `right` are the original operands in source order, never the
    /// receiver/argument orientation of the last attempted candidate.
    pub(crate) fn unsupported_operands_error(&mut self, operator: crate::interner::Symbol, left: Value, right: Value) -> crate::error::PhResult<RuntimeError> {
        let variant = self.unsupported_variant(false)?;
        let original_len = self.stack.len();
        self.stack.push(left);
        self.stack.push(right);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let left_handle = crate::typing::reify::runtime_type_of_value(self, left);
            let left_descriptor = self.reify_error_type_descriptor(left_handle)?;
            self.stack.push(left_descriptor);
            let right_handle = crate::typing::reify::runtime_type_of_value(self, right);
            let right_descriptor = self.reify_error_type_descriptor(right_handle)?;
            self.stack.push(right_descriptor);
            let operator_value = self.selector_error_value(operator)?;
            self.stack.push(operator_value);
            let error = self.construct_variant_value(variant, vec![operator_value, left_descriptor, right_descriptor])?;
            self.stack.push(error);
            let rendered = format!(
                "unsupported operands for {}: {} and {}",
                self.selector_display(operator),
                self.heap.class(left.class(self)).name,
                self.heap.class(right.class(self)).name
            );
            Ok(Self::raise_structured(error, rendered))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Reifies the exact declaring holder used by method reflection.
    ///
    /// Stable nominal declarations and synthetic module behavior use the
    /// source-owned data `TypeDescriptor` model. Runtime-generated classes
    /// without stable declaration authority retain the legacy runtime-typing
    /// descriptor fallback rather than fabricating source identity.
    fn reify_declaring_holder_descriptor(&mut self, holder: ClassId, receiver: Value) -> crate::error::PhResult<Value> {
        if let Some(declaration) = self.typing_registry.declaration_for_nominal(holder).cloned() {
            return crate::typing::descriptor_materialize::reify_declaration_type(self, &declaration)
                .map_err(|error| RuntimeError::Message(format!("declaring holder cannot be reified exactly: {error:?}")).into());
        }

        if let Some(module) = receiver.as_obj()
            && matches!(self.heap.try_get(module), Some(Object::Module(_)))
            && self.heap.module(module).behavior_class == Some(holder)
        {
            let runtime_module = self.heap.module(module).id.clone();
            if let Some(stable_module) = self.typing_registry.stable_module_identity(&runtime_module).cloned() {
                let owner = telos_type_meta::identity::StableDeclarationRef {
                    module: stable_module,
                    path: Box::new(["<module-behavior>".into()]),
                };
                return crate::typing::descriptor_materialize::reify_synthetic_module_behavior(self, &owner, module, holder)
                    .map_err(|error| RuntimeError::Message(format!("synthetic module holder cannot be reified exactly: {error:?}")).into());
            }
        }

        let handle = crate::typing::inspect::nominal_overlay(&mut self.runtime_typing_context, holder);
        self.reify_error_type_descriptor(handle)
    }

    /// Constructs the structured `Unimplemented(holder, selector)` error.
    ///
    /// `holder` is the declaring holder of the executing implementation, which
    /// may differ from the runtime receiver's class. `receiver` is retained so
    /// module functions can recover the exact synthetic `Module<m>` holder
    /// descriptor used by method reflection.
    pub(crate) fn unimplemented_error(&mut self, holder: ClassId, receiver: Value, selector: crate::interner::Symbol) -> crate::error::PhResult<RuntimeError> {
        let identity = CoreDeclarationIds::default().unimplemented;
        let descriptor_id = self
            .data_registry
            .descriptor_by_declaration(&identity)
            .ok_or_else(|| RuntimeError::Internal("canonical Unimplemented is not registered".into()))?;
        let original_len = self.stack.len();
        self.stack.push(receiver);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let holder_descriptor = self.reify_declaring_holder_descriptor(holder, receiver)?;
            self.stack.push(holder_descriptor);
            let selector_value = self.selector_error_value(selector)?;
            self.stack.push(selector_value);
            let error = self.construct_data_value(descriptor_id, vec![holder_descriptor, selector_value])?;
            self.stack.push(error);
            let rendered = format!("{}.{} is not implemented", self.heap.class(holder).name, self.selector_display(selector));
            Ok(Self::raise_structured(error, rendered))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Constructs a structured route type error without invoking guest code.
    pub(crate) fn route_type_error(
        &mut self,
        selector: crate::interner::Symbol,
        slot: u16,
        assigned: bool,
        actual: Value,
        expected: crate::typing::RuntimeTypeRef,
    ) -> crate::error::PhResult<RuntimeError> {
        let ids = CoreDeclarationIds::default();
        let data = self
            .data_registry
            .descriptor_by_declaration(&ids.type_error)
            .ok_or_else(|| RuntimeError::Internal("canonical TypeError is not registered".into()))?;
        let name = if assigned { "Assigned" } else { "Argument" };
        let slots = if assigned {
            vec![telos_common::selector::SelectorSlot::Positional]
        } else {
            vec![
                telos_common::selector::SelectorSlot::Positional,
                telos_common::selector::SelectorSlot::Positional,
            ]
        };
        let variant_selector = telos_common::selector::Selector::method(name, slots)
            .map_err(|error| RuntimeError::Internal(format!("invalid TypeCheckSite selector: {error}")))?;
        let variant = self
            .adt_registry
            .variant_by_semantic(&VariantId::new(ids.type_check_site, variant_selector))
            .ok_or_else(|| RuntimeError::Internal(format!("canonical TypeCheckSite::{name} is not registered")))?;
        let original_len = self.stack.len();
        self.stack.push(actual);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let expected_descriptor = self.reify_error_type_descriptor(expected)?;
            self.stack.push(expected_descriptor);
            let actual_type = crate::typing::reify::runtime_type_of_value(self, actual);
            let actual_descriptor = self.reify_error_type_descriptor(actual_type)?;
            self.stack.push(actual_descriptor);
            let selector_value = self.selector_error_value(selector)?;
            self.stack.push(selector_value);
            let args = if assigned {
                vec![selector_value]
            } else {
                vec![selector_value, Value::int(i64::from(slot))]
            };
            let site = self.construct_variant_value(variant, args)?;
            self.stack.push(site);
            let error = self.construct_data_value(data, vec![expected_descriptor, actual_descriptor, site])?;
            self.stack.push(error);
            let expected_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, expected);
            let actual_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, actual_type);
            let rendered = format!("expected {expected_text}, got {actual_text} at {} slot {slot}", self.selector_display(selector));
            Ok(Self::raise_structured(error, rendered))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Constructs `TypeError(site: Boundary)` for a `Dynamic` value that a typed
    /// boundary rejected, without invoking guest code.
    pub(crate) fn boundary_type_error(&mut self, actual: Value, expected: crate::typing::RuntimeTypeRef) -> crate::error::PhResult<RuntimeError> {
        let ids = CoreDeclarationIds::default();
        let data = self
            .data_registry
            .descriptor_by_declaration(&ids.type_error)
            .ok_or_else(|| RuntimeError::Internal("canonical TypeError is not registered".into()))?;
        let selector =
            telos_common::selector::Selector::getter("Boundary").map_err(|error| RuntimeError::Internal(format!("invalid TypeCheckSite selector: {error}")))?;
        let variant = self
            .adt_registry
            .variant_by_semantic(&VariantId::new(ids.type_check_site, selector))
            .ok_or_else(|| RuntimeError::Internal("canonical TypeCheckSite::Boundary is not registered".into()))?;
        let original_len = self.stack.len();
        self.stack.push(actual);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let expected_descriptor = self.reify_error_type_descriptor(expected)?;
            self.stack.push(expected_descriptor);
            let actual_type = crate::typing::reify::runtime_type_of_value(self, actual);
            let actual_descriptor = self.reify_error_type_descriptor(actual_type)?;
            self.stack.push(actual_descriptor);
            let site = self.construct_variant_value(variant, Vec::new())?;
            self.stack.push(site);
            let error = self.construct_data_value(data, vec![expected_descriptor, actual_descriptor, site])?;
            self.stack.push(error);
            let expected_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, expected);
            let actual_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, actual_type);
            Ok(Self::raise_structured(error, format!("expected {expected_text}, got {actual_text}")))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Constructs `TypeError(site: Result(selector))` for a dynamic result that
    /// is not a member of the caller's expected `R` (DSP-RESULT-EXPECTS).
    pub(crate) fn result_type_error(
        &mut self,
        selector: crate::interner::Symbol,
        actual: Value,
        expected: crate::typing::RuntimeTypeRef,
    ) -> crate::error::PhResult<RuntimeError> {
        let ids = CoreDeclarationIds::default();
        let data = self
            .data_registry
            .descriptor_by_declaration(&ids.type_error)
            .ok_or_else(|| RuntimeError::Internal("canonical TypeError is not registered".into()))?;
        let variant_selector = telos_common::selector::Selector::method("Result", vec![telos_common::selector::SelectorSlot::Positional])
            .map_err(|error| RuntimeError::Internal(format!("invalid TypeCheckSite selector: {error}")))?;
        let variant = self
            .adt_registry
            .variant_by_semantic(&VariantId::new(ids.type_check_site, variant_selector))
            .ok_or_else(|| RuntimeError::Internal("canonical TypeCheckSite::Result is not registered".into()))?;
        let original_len = self.stack.len();
        self.stack.push(actual);
        let result = (|| -> crate::error::PhResult<RuntimeError> {
            let expected_descriptor = self.reify_error_type_descriptor(expected)?;
            self.stack.push(expected_descriptor);
            let actual_type = crate::typing::reify::runtime_type_of_value(self, actual);
            let actual_descriptor = self.reify_error_type_descriptor(actual_type)?;
            self.stack.push(actual_descriptor);
            let selector_value = self.selector_error_value(selector)?;
            self.stack.push(selector_value);
            let site = self.construct_variant_value(variant, vec![selector_value])?;
            self.stack.push(site);
            let error = self.construct_data_value(data, vec![expected_descriptor, actual_descriptor, site])?;
            self.stack.push(error);
            let expected_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, expected);
            let actual_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, actual_type);
            let rendered = format!(
                "expected {expected_text}, got {actual_text} as the result of {}",
                self.selector_display(selector)
            );
            Ok(Self::raise_structured(error, rendered))
        })();
        self.stack.truncate(original_len);
        result
    }

    /// Finds a registered Universe `Unsupported` variant by canonical identity.
    pub(crate) fn unsupported_variant(&self, member: bool) -> Result<RuntimeVariantId, RuntimeError> {
        let (name, labels): (&str, &[&str]) = if member {
            ("Member", &["receiver", "selector"])
        } else {
            ("Operands", &["operator", "left", "right"])
        };
        let slots = labels
            .iter()
            .map(|label| telos_common::selector::SelectorSlot::Label((*label).to_string()))
            .collect::<Vec<_>>();
        let selector = telos_common::selector::Selector::method(name, slots)
            .map_err(|error| RuntimeError::Internal(format!("invalid Unsupported variant selector: {error}")))?;
        let identity = VariantId::new(CoreDeclarationIds::default().unsupported, selector);
        self.adt_registry
            .variant_by_semantic(&identity)
            .ok_or_else(|| RuntimeError::Internal(format!("canonical Unsupported::{name} is not registered")))
    }

    fn canonical_universe_enum_root(&self, owner: &DeclarationId) -> Option<ClassId> {
        let ids = CoreDeclarationIds::default();
        let key = if ids.is_option(owner) {
            telos_native_meta::UniverseKey::Option
        } else if ids.is_result(owner) {
            telos_native_meta::UniverseKey::Result
        } else if ids.is_ordering(owner) {
            telos_native_meta::UniverseKey::Ordering
        } else if ids.is_bool(owner) {
            telos_native_meta::UniverseKey::Bool
        } else {
            return None;
        };

        Some(self.universe.classes.resolve(key))
    }

    fn bind_native_option_classes(&mut self, spec: &EnumLoweringSpec) -> Result<RuntimeEnumClassBinding, RuntimeError> {
        let expected_some = VariantId::new(
            spec.owner.clone(),
            telos_common::selector::Selector::method("Some", vec![telos_common::selector::SelectorSlot::Positional])
                .map_err(|error| RuntimeError::Internal(error.to_string()))?,
        );

        let expected_none = VariantId::new(
            spec.owner.clone(),
            telos_common::selector::Selector::getter("None").map_err(|error| RuntimeError::Internal(error.to_string()))?,
        );

        let some_spec = spec
            .variants
            .iter()
            .find(|v| v.id == expected_some)
            .ok_or_else(|| RuntimeError::Internal("missing Option::Some variant in spec".into()))?;
        if some_spec.shape != VariantShape::Constructor || some_spec.payload_fields.len() != 1 {
            return Err(RuntimeError::Internal("invalid Option::Some variant shape or fields".into()));
        }

        let none_spec = spec
            .variants
            .iter()
            .find(|v| v.id == expected_none)
            .ok_or_else(|| RuntimeError::Internal("missing Option::None variant in spec".into()))?;
        if none_spec.shape != VariantShape::Singleton || !none_spec.payload_fields.is_empty() {
            return Err(RuntimeError::Internal("invalid Option::None variant shape or fields".into()));
        }

        if spec.variants.len() != 2 {
            return Err(RuntimeError::Internal("unexpected variant count for Option".into()));
        }

        let mut variants = BTreeMap::new();
        variants.insert(expected_some, self.universe.classes.some_class);
        variants.insert(expected_none, self.universe.classes.none_class);

        Ok(RuntimeEnumClassBinding {
            root: self.universe.classes.option_class,
            variants,
        })
    }

    fn allocate_general_variant_classes(&mut self, spec: &EnumLoweringSpec, root_class_id: ClassId) -> Result<BTreeMap<VariantId, ClassId>, RuntimeError> {
        let mut variants = BTreeMap::new();
        let metaclass_class = self.universe.classes.metaclass_class;
        for var_spec in spec.variants.iter() {
            let case_class_name = format!("{}::{}", spec.owner.name, var_spec.id.selector);
            let case_class_id = crate::universe::core_classes::make_class_pair(
                &mut self.heap,
                &case_class_name,
                root_class_id,
                metaclass_class,
                crate::heap::InstanceStratum::Value,
            );
            variants.insert(var_spec.id.clone(), case_class_id);
        }
        Ok(variants)
    }

    fn allocate_general_enum_classes(&mut self, spec: &EnumLoweringSpec) -> Result<RuntimeEnumClassBinding, RuntimeError> {
        let module = self
            .module_registry
            .get(&spec.owner.module)
            .map(|record| record.object)
            .or_else(|| self.entry_module())
            .or_else(|| self.universe_module())
            .ok_or_else(|| RuntimeError::Internal(format!("enum declaration module {} is not materialized", spec.owner.module)))?;
        let name_sym = self.interner.intern(&spec.owner.name);
        let root_class_id = self
            .consume_artifact_preallocated_class(module, name_sym, Some(self.universe.classes.sum_data_class))?
            .unwrap_or_else(|| self.create_class(module, &spec.owner.name, Some(self.universe.classes.sum_data_class)));
        self.heap.class_mut(root_class_id).stratum = crate::heap::InstanceStratum::Value;
        let variants = self.allocate_general_variant_classes(spec, root_class_id)?;

        Ok(RuntimeEnumClassBinding { root: root_class_id, variants })
    }

    fn bind_native_bool_classes(&mut self, spec: &EnumLoweringSpec) -> Result<RuntimeEnumClassBinding, RuntimeError> {
        let expected_true = VariantId::new(
            spec.owner.clone(),
            telos_common::selector::Selector::getter("True").map_err(|error| RuntimeError::Internal(error.to_string()))?,
        );
        let expected_false = VariantId::new(
            spec.owner.clone(),
            telos_common::selector::Selector::getter("False").map_err(|error| RuntimeError::Internal(error.to_string()))?,
        );

        let true_spec = spec
            .variants
            .iter()
            .find(|v| v.id == expected_true)
            .ok_or_else(|| RuntimeError::Internal("missing Bool::True variant in spec".into()))?;
        if true_spec.shape != VariantShape::Singleton || !true_spec.payload_fields.is_empty() {
            return Err(RuntimeError::Internal("invalid Bool::True variant shape or fields".into()));
        }

        let false_spec = spec
            .variants
            .iter()
            .find(|v| v.id == expected_false)
            .ok_or_else(|| RuntimeError::Internal("missing Bool::False variant in spec".into()))?;
        if false_spec.shape != VariantShape::Singleton || !false_spec.payload_fields.is_empty() {
            return Err(RuntimeError::Internal("invalid Bool::False variant shape or fields".into()));
        }

        if spec.variants.len() != 2 {
            return Err(RuntimeError::Internal("unexpected variant count for Bool".into()));
        }

        let mut variants = BTreeMap::new();
        variants.insert(expected_true, self.universe.classes.true_class);
        variants.insert(expected_false, self.universe.classes.false_class);

        Ok(RuntimeEnumClassBinding {
            root: self.universe.classes.bool_class,
            variants,
        })
    }

    fn bind_canonical_universe_enum_classes(&mut self, spec: &EnumLoweringSpec) -> Result<Option<RuntimeEnumClassBinding>, RuntimeError> {
        let Some(root) = self.canonical_universe_enum_root(&spec.owner) else {
            return Ok(None);
        };

        let ids = CoreDeclarationIds::default();
        if ids.is_option(&spec.owner) {
            if spec.representation != crate::adt::RuntimeAdtRepresentation::NativeOption {
                return Err(RuntimeError::Internal("canonical Universe Option must use NativeOption representation".into()));
            }
            return self.bind_native_option_classes(spec).map(Some);
        }

        if ids.is_bool(&spec.owner) {
            if spec.representation != crate::adt::RuntimeAdtRepresentation::NativeBool {
                return Err(RuntimeError::Internal("canonical Universe Bool must use NativeBool representation".into()));
            }
            return self.bind_native_bool_classes(spec).map(Some);
        }

        if spec.representation != crate::adt::RuntimeAdtRepresentation::General {
            return Err(RuntimeError::Internal(format!(
                "canonical Universe enum `{}` must use General representation",
                spec.owner.name
            )));
        }

        let variants = self.allocate_general_variant_classes(spec, root)?;
        Ok(Some(RuntimeEnumClassBinding { root, variants }))
    }

    fn class_binding_for_enum(&mut self, spec: &EnumLoweringSpec) -> Result<RuntimeEnumClassBinding, RuntimeError> {
        if let Some(binding) = self.bind_canonical_universe_enum_classes(spec)? {
            return Ok(binding);
        }

        match spec.representation {
            crate::adt::RuntimeAdtRepresentation::NativeOption => Err(RuntimeError::Internal(
                "NativeOption representation is reserved for canonical Universe Option".into(),
            )),
            crate::adt::RuntimeAdtRepresentation::NativeBool => Err(RuntimeError::Internal(
                "NativeBool representation is reserved for canonical Universe Bool".into(),
            )),
            crate::adt::RuntimeAdtRepresentation::General => self.allocate_general_enum_classes(spec),
        }
    }

    /// Bind an exact-case Method at its creation/installation site, using the
    /// semantic variant owner rather than a hidden behavior-class display name.
    pub(crate) fn bind_variant_callable_metadata(&mut self, variant: &VariantId, method: ObjRef) -> Result<(), RuntimeError> {
        use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDispatchSide, StableVariantRef};

        let Some(owner) = self
            .typing_registry
            .declaration_identity(&variant.owner.module, &variant.owner.name)
            .cloned()
            .or_else(|| {
                let id = self.adt_registry.enum_by_declaration(&variant.owner)?;
                let root = self.adt_registry.enum_descriptor(id)?.root_class;
                self.typing_registry.declaration_for_nominal(root).cloned()
            })
        else {
            // Native bootstrap can register cases before a metadata pool exists.
            return Ok(());
        };
        let stable = StableCallableRef {
            owner: StableCallableOwnerRef::Variant(StableVariantRef {
                owner,
                selector: variant.selector.encode().into(),
            }),
            side: StableDispatchSide::Instance,
            selector: self.resolve_symbol(self.heap.method(method).signature.selector).into(),
        };
        let Some(reference) = self.typing_registry.lookup_callable_metadata(&stable) else {
            // Older Universe artifacts may not publish synthesized case getters.
            // Do not fabricate a contract; checked invocation still requires one.
            return Ok(());
        };
        let record = crate::typing::side_table::RuntimeCallableRef {
            pool: reference.pool,
            record: reference.record,
        };
        self.typing_registry
            .method_semantics
            .insert_if_consistent(method, record)
            .map_err(|_| RuntimeError::Internal(format!("conflicting exact-case callable metadata for {stable:?}")))
    }

    /// Materializes and registers an enum declaration and its hidden case behavior classes.
    pub fn register_enum_from_spec(&mut self, spec: &EnumLoweringSpec) -> Result<ClassId, RuntimeError> {
        if let Some(enum_id) = self.adt_registry.enum_by_declaration(&spec.owner) {
            if let Some(desc) = self.adt_registry.enum_descriptor(enum_id) {
                if desc.representation != spec.representation {
                    return Err(RuntimeError::Internal(format!(
                        "enum `{}` is already registered with representation {:?}, requested {:?}",
                        spec.owner.name, desc.representation, spec.representation
                    )));
                }
                if let Some(expected_root) = self.canonical_universe_enum_root(&spec.owner)
                    && desc.root_class != expected_root
                {
                    return Err(RuntimeError::Internal(format!(
                        "canonical Universe enum `{}` is registered with a non-canonical runtime root",
                        spec.owner.name
                    )));
                }
                return Ok(desc.root_class);
            }
        }

        let class_binding = self.class_binding_for_enum(spec)?;
        let root_class_id = class_binding.root;
        let enum_id = self
            .adt_registry
            .register_enum_with_representation(spec.owner.clone(), root_class_id, spec.representation)
            .map_err(|error| RuntimeError::Internal(error.to_string()))?;

        let mut some_runtime_opt = None;
        let mut none_runtime_opt = None;
        let mut true_runtime_opt = None;
        let mut false_runtime_opt = None;

        for (idx, var_spec) in spec.variants.iter().enumerate() {
            let case_class_id = *class_binding
                .variants
                .get(&var_spec.id)
                .ok_or_else(|| RuntimeError::Internal(format!("missing runtime behavior class for variant `{}`", var_spec.id.selector)))?;
            let discriminant =
                CaseDiscriminant(u32::try_from(idx).map_err(|_| RuntimeError::Message(format!("enum `{}` has too many variants", spec.owner.name)))?);
            let shape = match var_spec.shape {
                VariantShape::Singleton => RuntimeVariantShape::Singleton,
                VariantShape::Constructor => RuntimeVariantShape::Constructor,
            };
            let payload_arity = u16::try_from(var_spec.payload_fields.len())
                .map_err(|_| RuntimeError::Message(format!("variant `{}` has too many payload fields", var_spec.id.selector)))?;

            let runtime_var_id = self
                .adt_registry
                .register_variant(var_spec.id.clone(), enum_id, discriminant, shape, payload_arity, case_class_id, None);

            if spec.representation == crate::adt::RuntimeAdtRepresentation::General {
                let layout = var_spec
                    .layout
                    .as_ref()
                    .ok_or_else(|| RuntimeError::Internal("missing general variant layout".into()))?
                    .build_layout()
                    .map_err(|e| RuntimeError::Internal(e.into()))?;
                if layout.components.len() != usize::from(payload_arity) {
                    return Err(RuntimeError::Internal("variant layout arity mismatch".into()));
                }
                let layout_id = self.heap.product_layouts.register(layout);
                self.adt_registry.variant_descriptor_mut(runtime_var_id).unwrap().layout = Some(layout_id);
            }

            if spec.representation == crate::adt::RuntimeAdtRepresentation::NativeOption {
                if let telos_common::selector::SelectorBase::Named(name) = &var_spec.id.selector.base {
                    if name == "Some" {
                        some_runtime_opt = Some(runtime_var_id);
                    } else if name == "None" {
                        none_runtime_opt = Some(runtime_var_id);
                    }
                }
            }

            if spec.representation == crate::adt::RuntimeAdtRepresentation::NativeBool {
                if let telos_common::selector::SelectorBase::Named(name) = &var_spec.id.selector.base {
                    if name == "True" {
                        true_runtime_opt = Some(runtime_var_id);
                    } else if name == "False" {
                        false_runtime_opt = Some(runtime_var_id);
                    }
                }
            }

            if let Some(module) = self.entry_module().or_else(|| self.universe_module()) {
                for field in var_spec.payload_fields.iter() {
                    // Slot-only payload state is not a behavioral projection.
                    if field.local_name.starts_with('_') {
                        continue;
                    }
                    let slot = field.slot;
                    let getter_name = &field.local_name;
                    let sig_str = crate::method::make_signature(getter_name, crate::method::SignatureKind::Getter);
                    let selector_sym = self.interner.intern(&sig_str);

                    let mut chunk = crate::chunk::Chunk::new();
                    chunk.add_instruction(crate::bytecode::Bytecode::GetLocal(0), telos_common::range::EmptySourceRange);
                    chunk.add_instruction(crate::bytecode::Bytecode::GetVariantPayload(slot), telos_common::range::EmptySourceRange);
                    chunk.add_instruction(crate::bytecode::Bytecode::Return, telos_common::range::EmptySourceRange);

                    let callable = std::rc::Rc::new(crate::callable::Callable {
                        chunk,
                        max_slots: 1,
                        num_upvalues: 0,
                        upvalues: Vec::new(),
                        arity: 0,
                        parameter_shape: crate::parameters::ParameterShape::closure(0, false),
                        name_sym: selector_sym,
                        local_names: vec![self.interner.intern("self")],
                    });

                    let closure_ref = self.heap.alloc(Object::Closure(Box::new(crate::heap::ClosureObject {
                        callable,
                        module,
                        upvalues: Vec::new(),
                        lexical_class: Some(case_class_id),
                        super_anchor: Some(case_class_id),
                        foreign_receiver_guard: None,
                        needs_intrinsic_context: false,
                        intrinsic_context: None,
                        bilateral_capture: None,
                    })));

                    let method = crate::method::MethodObject::new(
                        crate::method::Signature::new(selector_sym, crate::method::SignatureKind::Getter, 0),
                        crate::method::MethodKind::Closure(closure_ref),
                        Some(case_class_id),
                    );
                    let method_ref = self.heap.alloc(Object::Method(Box::new(method)));
                    self.bind_variant_callable_metadata(&var_spec.id, method_ref)?;
                    self.heap.class_mut(case_class_id).methods.insert(selector_sym, method_ref);
                }
                if !var_spec.payload_fields.is_empty() {
                    self.publish_dispatch_class(case_class_id);
                }
            }

            if shape == RuntimeVariantShape::Singleton {
                let singleton_val = match spec.representation {
                    crate::adt::RuntimeAdtRepresentation::NativeOption => Value::none(),
                    crate::adt::RuntimeAdtRepresentation::NativeBool => {
                        if let telos_common::selector::SelectorBase::Named(name) = &var_spec.id.selector.base {
                            if name == "True" { Value::bool(true) } else { Value::bool(false) }
                        } else {
                            Value::bool(false)
                        }
                    }
                    crate::adt::RuntimeAdtRepresentation::General => Value::adt_singleton(runtime_var_id),
                };
                if let Some(desc_mut) = self.adt_registry.variant_descriptor_mut(runtime_var_id) {
                    desc_mut.singleton = Some(singleton_val);
                }
            }
        }

        if spec.representation == crate::adt::RuntimeAdtRepresentation::NativeOption {
            if let (Some(some_rt), Some(none_rt)) = (some_runtime_opt, none_runtime_opt) {
                let _ = self.adt_registry.bind_native_option_variants(some_rt, none_rt);
            }
        }

        if spec.representation == crate::adt::RuntimeAdtRepresentation::NativeBool {
            if let (Some(true_rt), Some(false_rt)) = (true_runtime_opt, false_runtime_opt) {
                let _ = self.adt_registry.bind_native_bool_variants(true_rt, false_rt);
            }
        }

        if CoreDeclarationIds::default().is_ordering(&spec.owner) {
            self.adt_registry.bind_canonical_ordering()?;
        }
        Ok(root_class_id)
    }

    /// Ensures that canonical Universe sums with native immediate representations (Option, Bool)
    /// are registered in the ADT registry so their variants and specializations can be resolved immediately.
    pub fn ensure_canonical_universe_enum_registered(&mut self, owner: &DeclarationId) -> Result<(), RuntimeError> {
        let ids = CoreDeclarationIds::default();
        if ids.is_option(owner) {
            if self.adt_registry.enum_by_declaration(owner).is_some() {
                return Ok(());
            }
            let some_id = VariantId::new(
                owner.clone(),
                telos_common::selector::Selector::method("Some", vec![telos_common::selector::SelectorSlot::Positional])
                    .map_err(|e| RuntimeError::Internal(e.to_string()))?,
            );
            let none_id = VariantId::new(
                owner.clone(),
                telos_common::selector::Selector::getter("None").map_err(|e| RuntimeError::Internal(e.to_string()))?,
            );
            let spec = EnumLoweringSpec {
                owner: owner.clone(),
                representation: crate::adt::RuntimeAdtRepresentation::NativeOption,
                variants: vec![
                    crate::modules::semantic_lowering::VariantLoweringSpec {
                        id: some_id.clone(),
                        shape: VariantShape::Constructor,
                        payload_fields: vec![crate::modules::semantic_lowering::VariantFieldLoweringSpec {
                            id: telos_semantic::identity::VariantFieldId::new(some_id, 0),
                            slot: 0,
                            local_name: "value".into(),
                        }]
                        .into(),
                        layout: None,
                    },
                    crate::modules::semantic_lowering::VariantLoweringSpec {
                        id: none_id,
                        shape: VariantShape::Singleton,
                        payload_fields: vec![].into(),
                        layout: None,
                    },
                ]
                .into(),
            };
            self.register_enum_from_spec(&spec)?;
        } else if ids.is_bool(owner) {
            if self.adt_registry.enum_by_declaration(owner).is_some() {
                return Ok(());
            }
            let true_id = VariantId::new(
                owner.clone(),
                telos_common::selector::Selector::getter("True").map_err(|e| RuntimeError::Internal(e.to_string()))?,
            );
            let false_id = VariantId::new(
                owner.clone(),
                telos_common::selector::Selector::getter("False").map_err(|e| RuntimeError::Internal(e.to_string()))?,
            );
            let spec = EnumLoweringSpec {
                owner: owner.clone(),
                representation: crate::adt::RuntimeAdtRepresentation::NativeBool,
                variants: vec![
                    crate::modules::semantic_lowering::VariantLoweringSpec {
                        id: true_id,
                        shape: VariantShape::Singleton,
                        payload_fields: vec![].into(),
                        layout: None,
                    },
                    crate::modules::semantic_lowering::VariantLoweringSpec {
                        id: false_id,
                        shape: VariantShape::Singleton,
                        payload_fields: vec![].into(),
                        layout: None,
                    },
                ]
                .into(),
            };
            self.register_enum_from_spec(&spec)?;
        }
        Ok(())
    }

    /// Resolves and interns a RuntimeSumSpecializationId from a lowering spec.
    pub fn get_or_bind_sum_specialization(
        &mut self,
        spec: &crate::modules::semantic_lowering::VariantConstructionLoweringSpec,
    ) -> Result<RuntimeSumSpecializationId, RuntimeError> {
        use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
        if self.adt_registry.enum_by_declaration(&spec.variant.owner).is_none() {
            let _ = self.ensure_canonical_universe_enum_registered(&spec.variant.owner);
        }
        let enum_id = self
            .adt_registry
            .enum_by_declaration(&spec.variant.owner)
            .ok_or_else(|| RuntimeError::Internal(format!("unregistered enum declaration: {:?}", spec.variant)))?;
        let type_recipe = if let Some(exact_type_metadata) = spec.exact_type.as_ref() {
            let existing_pool = self
                .typing_registry
                .pools()
                .iter()
                .find(|pool| std::sync::Arc::ptr_eq(&pool.bundle, exact_type_metadata) || pool.bundle.as_ref() == exact_type_metadata.as_ref())
                .map(|pool| pool.id);
            let pool = match existing_pool {
                Some(id) => id,
                None => {
                    let id = MetadataPoolId(self.typing_registry.pool_count() as u32);
                    let loaded = crate::typing::loader::load_metadata_bundle(id, exact_type_metadata.clone(), &Default::default())
                        .map_err(|error| RuntimeError::Internal(error.to_string()))?;
                    self.typing_registry.register_pool(loaded)
                }
            };
            let node = exact_type_metadata
                .runtime_roots
                .first()
                .ok_or_else(|| RuntimeError::Internal("missing exact sum type".into()))?
                .form;
            let base_type = RuntimeTypeRef::Base { pool, node };
            match spec.type_recipe {
                crate::typing::RuntimeTypeRecipe::Closed(_) => crate::typing::RuntimeTypeRecipe::Closed(base_type),
                crate::typing::RuntimeTypeRecipe::Template(_) => crate::typing::RuntimeTypeRecipe::Template(base_type),
            }
        } else {
            spec.type_recipe
        };
        let env_id = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY);
        let env = self
            .runtime_type_environments
            .get(env_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("missing active runtime type environment".into()))?;
        let exact_type = crate::typing::instantiate_type_recipe(type_recipe, &env, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("generic sum type could not be instantiated".into()))?;
        let spec_id = self.adt_registry.get_or_register_specialization(enum_id, exact_type);
        Ok(spec_id)
    }

    /// Central variant value constructor.
    pub fn construct_variant_value(&mut self, variant: RuntimeVariantId, payload: Vec<Value>) -> Result<Value, RuntimeError> {
        self.construct_variant_value_with_specialization(variant, payload, None)
    }

    /// Central variant value constructor with specialization.
    pub fn construct_variant_value_with_specialization(
        &mut self,
        variant: RuntimeVariantId,
        payload: Vec<Value>,
        specialization: Option<RuntimeSumSpecializationId>,
    ) -> Result<Value, RuntimeError> {
        self.construct_variant_value_with_evidence(
            variant,
            payload,
            specialization,
            crate::typing::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    pub(super) fn construct_variant_value_with_evidence(
        &mut self,
        variant: RuntimeVariantId,
        payload: Vec<Value>,
        specialization: Option<RuntimeSumSpecializationId>,
        constructor_type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> Result<Value, RuntimeError> {
        let variant_desc = self
            .adt_registry
            .variant_descriptor(variant)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("unknown runtime variant {}", variant.raw())))?;

        let enum_desc = self
            .adt_registry
            .enum_descriptor(variant_desc.enum_id)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal(format!("unknown runtime enum {}", variant_desc.enum_id.raw())))?;

        if constructor_type_environment != crate::typing::RuntimeTypeEnvironmentId::EMPTY {
            let Some(type_env) = self.runtime_type_environments.get(constructor_type_environment) else {
                return Err(RuntimeError::Internal("unknown variant constructor type environment".into()));
            };
            if type_env.self_type.is_some() {
                return Err(RuntimeError::Internal("variant constructor type environment cannot carry Self".into()));
            }
            if enum_desc.representation != crate::adt::RuntimeAdtRepresentation::General || variant_desc.shape == RuntimeVariantShape::Singleton {
                return Err(RuntimeError::Internal("variant representation cannot retain constructor type bindings".into()));
            }
        }

        if conformance_environment != crate::typing::RuntimeConformanceEnvironmentId::EMPTY {
            if self.runtime_conformance_environments.get(conformance_environment).is_none() {
                return Err(RuntimeError::Internal("unknown variant constructor evidence environment".into()));
            }
            if enum_desc.representation != crate::adt::RuntimeAdtRepresentation::General || variant_desc.shape == RuntimeVariantShape::Singleton {
                return Err(RuntimeError::Internal("variant representation cannot retain constructor evidence".into()));
            }
        }

        match enum_desc.representation {
            crate::adt::RuntimeAdtRepresentation::NativeOption => {
                let ids = self
                    .adt_registry
                    .native_option_variants()
                    .ok_or_else(|| RuntimeError::Internal("native Option variants are not bound".into()))?;

                if variant == ids.none {
                    if !payload.is_empty() {
                        return Err(RuntimeError::Message(format!("variant None takes 0 arguments, got {}", payload.len())));
                    }
                    return Ok(specialization.map_or_else(Value::none, Value::none_with_specialization));
                }

                if variant == ids.some {
                    let [value] = payload.as_slice() else {
                        return Err(RuntimeError::Message(format!("variant Some takes 1 argument, got {}", payload.len())));
                    };
                    return self.wrap_some_value(*value, specialization);
                }

                Err(RuntimeError::Internal("non-Option variant registered under NativeOption representation".into()))
            }
            crate::adt::RuntimeAdtRepresentation::NativeBool => {
                let ids = self
                    .adt_registry
                    .native_bool_variants()
                    .ok_or_else(|| RuntimeError::Internal("native Bool variants are not bound".into()))?;

                if !payload.is_empty() {
                    return Err(RuntimeError::Message(format!("boolean variant takes 0 arguments, got {}", payload.len())));
                }

                if variant == ids.true_variant {
                    return Ok(Value::bool(true));
                }

                if variant == ids.false_variant {
                    return Ok(Value::bool(false));
                }

                Err(RuntimeError::Internal("non-Bool variant registered under NativeBool representation".into()))
            }
            crate::adt::RuntimeAdtRepresentation::General => {
                if payload.len() != usize::from(variant_desc.payload_arity) {
                    return Err(RuntimeError::Message(format!(
                        "variant expects {} arguments, got {}",
                        variant_desc.payload_arity,
                        payload.len()
                    )));
                }
                if variant_desc.shape == RuntimeVariantShape::Singleton {
                    return Ok(specialization.map_or_else(
                        || variant_desc.singleton.unwrap_or_else(|| Value::adt_singleton(variant)),
                        |s| Value::adt_singleton_with_specialization(variant, s),
                    ));
                }
                let layout_id = variant_desc.layout.ok_or_else(|| RuntimeError::Internal("missing variant layout".into()))?;
                let layout = self
                    .heap
                    .product_layouts
                    .get(layout_id)
                    .ok_or_else(|| RuntimeError::Internal("unknown variant layout".into()))?;
                let storage = crate::product::ProductStorage::from_values(layout_id, layout, &payload).map_err(|e| RuntimeError::Internal(e.into()))?;
                let mut case = crate::heap::AdtCaseObject::new_with_specialization(variant, storage, specialization);
                case.constructor_type_environment = constructor_type_environment;
                case.conformance_environment = conformance_environment;
                Ok(Value::obj(self.heap.alloc(crate::heap::Object::AdtCase(Box::new(case)))))
            }
        }
    }

    /// Returns whether `value` represents a surface `Option` (`None`, immediate
    /// `Some`, or heap-boxed specialized `OptionSome`).
    #[inline]
    pub fn is_option_value(&self, value: Value) -> bool {
        value.is_option() || self.is_boxed_some_value(value)
    }

    /// Returns whether `value` is a heap-boxed `Object::OptionSome`.
    #[inline]
    pub fn is_boxed_some_value(&self, value: Value) -> bool {
        value.as_obj().is_some_and(|id| matches!(self.heap.get(id), Object::OptionSome(_)))
    }

    /// Returns whether `value` represents `Option::Some` (immediate or boxed).
    #[inline]
    pub fn is_some_value(&self, value: Value) -> bool {
        value.is_some() || self.is_boxed_some_value(value)
    }

    /// Unwraps exactly one `Option::Some` layer (immediate or boxed), preserving
    /// any inner specialization intact.
    #[inline]
    pub fn unwrap_some_value(&self, value: Value) -> Option<Value> {
        if let Some(inner) = value.unwrap_some() {
            return Some(inner);
        }
        if let Some(id) = value.as_obj()
            && let Object::OptionSome(opt) = self.heap.get(id)
        {
            return Some(opt.payload);
        }
        None
    }

    /// Peels exactly one `Option` layer (immediate or boxed) for `Option.match`.
    pub(crate) fn option_case_value(&self, value: Value) -> crate::value::OptionCase {
        if value.is_none() {
            crate::value::OptionCase::None
        } else if let Some(inner) = self.unwrap_some_value(value) {
            crate::value::OptionCase::Some(inner)
        } else {
            crate::value::OptionCase::NotOption
        }
    }

    /// Wraps `value` in one `Option::Some` layer with an optional exact
    /// specialization. Uses zero-allocation immediate compression whenever no
    /// inner specialization can be overwritten; allocates [`Object::OptionSome`]
    /// when nesting a specialized `Some` inside another `Some`.
    pub fn wrap_some_value(&mut self, value: Value, specialization: Option<RuntimeSumSpecializationId>) -> Result<Value, RuntimeError> {
        if value.is_nil() {
            return Err(RuntimeError::Internal("private Nil cannot be wrapped in Some".into()));
        }
        if value.is_uninitialized_binding() {
            return Err(RuntimeError::Internal("uninitialized binding cannot be wrapped in Some".into()));
        }
        if !self.is_some_value(value) {
            return match specialization {
                Some(spec) => value.wrap_some_with_specialization(spec),
                None => value.wrap_some(),
            };
        }
        if specialization.is_none() && value.is_some() && value.some_specialization().is_none() {
            return value.wrap_some();
        }
        let obj_ref = self.heap.alloc_option_some(value, specialization);
        Ok(Value::obj(obj_ref))
    }

    /// Part-5 runtime primitive: returns the RuntimeSumSpecializationId of a sum value if any.
    pub fn runtime_sum_specialization_of(&self, value: Value) -> Option<RuntimeSumSpecializationId> {
        if value.is_none() {
            value.none_specialization()
        } else if value.is_some() {
            value.some_specialization()
        } else if value.is_adt_singleton() {
            value.adt_singleton_specialization()
        } else if let Some(obj_ref) = value.as_obj() {
            match self.heap.get(obj_ref) {
                Object::AdtCase(case) => case.specialization,
                Object::OptionSome(opt) => opt.specialization,
                _ => None,
            }
        } else {
            None
        }
    }

    /// Part-5 runtime primitive: returns the RuntimeVariantId of an ADT value if any.
    pub fn runtime_variant_of(&self, value: Value) -> Option<RuntimeVariantId> {
        if let Some(rid) = value.as_adt_singleton() {
            return Some(rid);
        }
        if let Some(obj_ref) = value.as_obj() {
            match self.heap.get(obj_ref) {
                Object::AdtCase(case) => return Some(case.variant),
                Object::OptionSome(_) => {
                    return self.adt_registry.native_option_variants().map(|variants| variants.some);
                }
                _ => {}
            }
        }
        if value.is_option() {
            if let Some(variants) = self.adt_registry.native_option_variants() {
                return Some(if value.is_none() { variants.none } else { variants.some });
            }
        }
        if let Some(b) = value.as_bool() {
            if let Some(variants) = self.adt_registry.native_bool_variants() {
                return Some(if b { variants.true_variant } else { variants.false_variant });
            }
        }
        None
    }

    /// Part-5 runtime primitive: tests if a value is a specific variant.
    pub fn value_is_variant(&self, value: Value, expected: RuntimeVariantId) -> bool {
        self.runtime_variant_of(value) == Some(expected)
    }

    /// Part-5 runtime primitive: returns the payload length of an ADT case value.
    pub fn case_payload_len(&self, value: Value) -> Option<usize> {
        if value.is_adt_singleton() {
            return Some(0);
        }
        if let Some(obj_ref) = value.as_obj() {
            match self.heap.get(obj_ref) {
                Object::AdtCase(case) => {
                    return self.heap.product_layouts.get(case.storage.layout_id()).map(|layout| layout.components.len());
                }
                Object::OptionSome(_) => return Some(1),
                _ => {}
            }
        }
        if value.is_option() {
            return Some(if value.is_none() { 0 } else { 1 });
        }
        if value.is_bool() {
            return Some(0);
        }
        None
    }

    /// Part-5 runtime primitive: extracts a payload slot from an ADT case value.
    pub fn case_payload_at(&self, value: Value, index: usize) -> Result<Value, RuntimeError> {
        if value.is_adt_singleton() {
            return Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 0 });
        }
        if let Some(obj_ref) = value.as_obj() {
            match self.heap.get(obj_ref) {
                Object::AdtCase(case) => {
                    let layout = self
                        .heap
                        .product_layouts
                        .get(case.storage.layout_id())
                        .ok_or_else(|| RuntimeError::Internal("unknown variant layout".into()))?;
                    let invalid = || RuntimeError::InvalidVariantPayloadSlot {
                        slot: index,
                        len: layout.components.len(),
                    };
                    let index = u32::try_from(index).map_err(|_| invalid())?;
                    return case.storage.load_component(layout, index).map_err(|_| invalid());
                }
                Object::OptionSome(opt) => {
                    return if index == 0 {
                        Ok(opt.payload)
                    } else {
                        Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 1 })
                    };
                }
                _ => {}
            }
        }
        if value.is_option() {
            if value.is_none() {
                return Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 0 });
            } else if value.is_some() {
                if index == 0 {
                    return Ok(value.unwrap_some().expect("checked is_some"));
                } else {
                    return Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 1 });
                }
            }
        }
        if value.is_bool() {
            return Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 0 });
        }
        Err(RuntimeError::InvalidVariantPayloadSlot { slot: index, len: 0 })
    }

    /// Returns the hidden case behavior class for an ADT value.
    pub fn case_behavior_class(&self, value: Value) -> Option<ClassId> {
        let rid = self.runtime_variant_of(value)?;
        self.adt_registry.variant_descriptor(rid).map(|d| d.behavior_class)
    }
}

#[cfg(test)]
mod structured_error_tests {
    use crate::error::RuntimeError;
    use crate::value::Value;
    use crate::vm::VM;

    fn raised(error: RuntimeError) -> (Value, String) {
        match error {
            RuntimeError::Raise { error, rendered, .. } => (error, rendered),
            other => panic!("expected structured raise, got {other:?}"),
        }
    }

    fn assert_survives_gc(vm: &mut VM, error: Value) {
        vm.stack.push(error);
        vm.force_gc();
        let kept = vm.stack.pop().expect("rooted error");
        assert!(kept.same_as(&error));
        let obj = kept.as_obj().or_else(|| error.as_obj());
        if let Some(id) = obj {
            assert!(vm.heap.try_get(id).is_some(), "error object was collected");
        }
    }

    #[test]
    fn constrained_variant_instances_retain_distinct_runtime_witnesses() {
        use crate::heap::Object;
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        use std::sync::Arc;

        let source = r#"
trait Marker { marked -> Int }
data First(_ value: Int)
impl Marker for First { marked -> Int = self.value }
data Second(_ value: Int)
impl Marker for Second { marked -> Int = self.value + 1 }
data Packed {
    Pack<X>(_ value: X) -> Packed
        where X |= Marker
}
class Build {
    Self.forwarded<X>(_ value: X) -> Packed where X |= Marker { Packed::Pack(value) }
}
let first = Packed::Pack(First(6))
let second = Build.forwarded(Second(6))
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile constrained cases");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("construct both cases");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let binding = |vm: &VM, name: &str| vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap();
        let first = binding(&vm, "first");
        let second = binding(&vm, "second");
        assert_eq!(vm.runtime_variant_of(first), vm.runtime_variant_of(second));
        assert_eq!(vm.runtime_sum_specialization_of(first), vm.runtime_sum_specialization_of(second));
        let evidence = |vm: &VM, value: Value| {
            let Object::AdtCase(case) = vm.heap.get(value.as_obj().unwrap()) else {
                panic!("expected a heap case")
            };
            case.conformance_environment
        };
        let first_evidence = evidence(&vm, first);
        let second_evidence = evidence(&vm, second);
        let first_target = vm.runtime_conformance_environments.target(first_evidence, 0).expect("first checked witness");
        let second_target = vm
            .runtime_conformance_environments
            .target(second_evidence, 0)
            .expect("forwarded checked witness");
        assert_ne!(first_evidence, second_evidence);
        assert_ne!(first_target, second_target);
        vm.stack.extend([first, second]);
        vm.force_gc();
        assert_eq!(evidence(&vm, first), first_evidence);
        assert_eq!(evidence(&vm, second), second_evidence);
        assert!(vm.heap.try_get(first_target).is_some());
        assert!(vm.heap.try_get(second_target).is_some());
    }

    #[test]
    fn case_ordering_reads_the_witness_on_the_matched_value() {
        let source = r#"
from universe.traits import PartialOrd
from universe.ordering import Ordering
data Price(_ amount: Int)
impl PartialOrd for Price {
    <=>(_ other: Price) -> Ordering = self.amount <=> other.amount
}
data Rank(_ amount: Int)
impl PartialOrd for Rank {
    <=>(_ other: Rank) -> Ordering = other.amount <=> self.amount
}
data Comparison {
    Greater<X>(_ left: X, _ right: X) -> Comparison where X |= PartialOrd
}
fn greater(_ comparison: Comparison) -> Bool {
    match comparison {
        Comparison::Greater(left, right) => left > right
    }
}
print(greater(Comparison::Greater(Price(3), Price(1))))
print(greater(Comparison::Greater(Rank(3), Rank(1))))
data Operand<X> { Literal(_ value: X) }
fn evaluate<X>(_ operand: Operand<X>) -> X {
    match operand { Operand::Literal(value) => value }
}
data NestedComparison {
    Greater<X>(_ left: Operand<X>, _ right: Operand<X>) -> NestedComparison where X |= PartialOrd
}
fn greaterNested(_ comparison: NestedComparison) -> Bool {
    match comparison {
        NestedComparison::Greater(left, right) => evaluate(left) > evaluate(right)
    }
}
print(greaterNested(NestedComparison::Greater(Operand::Literal(Price(3)), Operand::Literal(Price(1)))))
print(greaterNested(NestedComparison::Greater(Operand::Literal(Rank(3)), Operand::Literal(Rank(1)))))
"#;
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        let directory = tempfile::tempdir().expect("temporary source directory");
        let path = directory.path().join("case_ordering.telos");
        std::fs::write(&path, source).expect("write ordering fixture");
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Module(path)).expect("compile case comparisons");
        let mut vm = VM::new();
        let output = crate::vm::BufferedOutput::new();
        let captured = output.handle();
        vm.set_output(Box::new(output));
        vm.run_compiled(&program).expect("dispatch both case comparisons");
        assert_eq!(captured.bytes(), b"true\nfalse\ntrue\nfalse\n");
    }

    #[test]
    fn unsupported_member_names_receiver_and_selector() {
        let mut vm = VM::new();
        let selector = vm.interner.intern("+(_)");
        let (error, rendered) = raised(vm.unsupported_member_error(Value::int(1), selector).expect("construct"));
        assert!(rendered.contains("Int") && rendered.contains('+'), "{rendered}");
        let variant = vm.runtime_variant_of(error).expect("Unsupported variant");
        assert_eq!(variant, vm.unsupported_variant(true).unwrap());
        assert_survives_gc(&mut vm, error);
    }

    #[test]
    fn unsupported_operands_keeps_original_operand_order() {
        let mut vm = VM::new();
        let operator = vm.interner.intern("+(_)");
        let right = vm.alloc_string_value("x".to_owned());
        let (error, rendered) = raised(vm.unsupported_operands_error(operator, Value::int(1), right).expect("construct"));
        assert!(rendered.contains("Int and String"), "{rendered}");
        let variant = vm.runtime_variant_of(error).expect("Unsupported variant");
        assert_eq!(variant, vm.unsupported_variant(false).unwrap());
        assert_survives_gc(&mut vm, error);
    }

    #[test]
    fn unimplemented_uses_declaring_holder_not_receiver_class() {
        let mut vm = VM::new();
        let holder = vm.universe.classes.number_class;
        let selector = vm.interner.intern("+(_)");
        let (error, rendered) = raised(vm.unimplemented_error(holder, Value::int(1), selector).expect("construct"));
        assert!(rendered.starts_with("Number."), "{rendered}");
        assert_survives_gc(&mut vm, error);
    }

    #[test]
    fn module_unimplemented_uses_source_owned_synthetic_holder_descriptor() {
        let mut vm = VM::new();
        let module = vm.create_module("feature", "source://feature");
        let runtime_module = vm.heap.module(module).id.clone();
        let stable_module = telos_type_meta::identity::StableModuleRef {
            project: telos_type_meta::identity::StableProjectRef::SourceArtifact {
                logical_uri: "source://feature".into(),
                source_fingerprint: telos_type_meta::fingerprint::Fingerprint128::from_u128(0xfeed),
            },
            path: Box::new([]),
        };
        vm.typing_registry.register_module_identity(runtime_module, stable_module.clone());

        let holder = vm.ensure_module_behavior_class(module);
        let selector = vm.interner.intern("stub");
        let owner = telos_type_meta::identity::StableDeclarationRef {
            module: stable_module,
            path: Box::new(["<module-behavior>".into()]),
        };

        assert!(vm.typing_registry.type_constructor_handle(&owner).is_none());
        let (error, rendered) = raised(
            vm.unimplemented_error(holder, Value::obj(module), selector)
                .expect("module Unimplemented construction"),
        );
        assert!(rendered.starts_with("Module<feature>."), "{rendered}");
        assert!(
            vm.typing_registry.type_constructor_handle(&owner).is_some(),
            "module Unimplemented holder must use the source-owned synthetic TypeConstructor path"
        );
        assert_survives_gc(&mut vm, error);
    }
}
