//! VM execution and registration support for data types (LANG005).

use crate::data::{RuntimeDataComponent, RuntimeDataDescriptorId};
use crate::error::RuntimeError;
use crate::heap::{ClassId, Object};
use crate::modules::semantic_lowering::DataDeclarationLoweringSpec;
use crate::product::ProductStorage;
use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
use crate::value::Value;
use crate::vm::VM;

impl VM {
    /// Projects a compiler-certified exact physical type into the existing
    /// product slot representations. This is intentionally based on type
    /// identity rather than a sample runtime value: arbitrary-precision `Int`
    /// remains a traced `Value` slot, while the supported scalar types use
    /// their existing packed forms.
    pub(crate) fn product_slot_repr_for_physical_type(&self, physical_type: RuntimeTypeRef) -> crate::product::ProductSlotRepr {
        let Some(class) = crate::typing::inspect::nominal_class(&self.runtime_typing_context, &self.typing_registry, physical_type) else {
            return crate::product::ProductSlotRepr::Value;
        };

        if class == self.universe.classes.float_class {
            crate::product::ProductSlotRepr::Float64
        } else if class == self.universe.classes.bool_class {
            crate::product::ProductSlotRepr::Bool
        } else if class == self.universe.classes.symbol_class {
            crate::product::ProductSlotRepr::Symbol
        } else {
            crate::product::ProductSlotRepr::Value
        }
    }

    /// Composes exact physical type overrides with a logical product layout.
    /// Components without overrides retain their original representations and
    /// logical indexes. The returned spec remains the input to the existing
    /// product layout registry; this helper does not create layout identity.
    pub(crate) fn compose_product_layout_with_physical_type_overrides(
        &self,
        logical_layout: &crate::product::ProductLayoutSpec,
        overrides: impl IntoIterator<Item = (u32, RuntimeTypeRef)>,
    ) -> Result<crate::product::ProductLayoutSpec, &'static str> {
        let mut components = logical_layout.components.to_vec();
        let mut seen = std::collections::HashSet::new();

        for (logical_index, physical_type) in overrides {
            if !seen.insert(logical_index) {
                return Err("duplicate physical product slot override");
            }
            let Some(component) = components.iter_mut().find(|component| component.logical_index == logical_index) else {
                return Err("physical product slot override has no logical component");
            };
            component.repr = self.product_slot_repr_for_physical_type(physical_type);
        }

        Ok(crate::product::ProductLayoutSpec::new(components))
    }

    /// Materializes and registers a data declaration and its behavior class.
    pub fn register_data_from_spec(&mut self, spec: &DataDeclarationLoweringSpec) -> Result<ClassId, RuntimeError> {
        let components = spec
            .components
            .iter()
            .map(|component| RuntimeDataComponent {
                id: component.id.clone(),
                local_name: component.local_name.clone(),
                logical_index: component.logical_index,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        crate::data::validate_component_schema(&spec.owner, &components).map_err(|error| RuntimeError::Internal(error.into()))?;
        self.install_data_storage_representations(&spec.owner)?;

        if let Some(class) = self.data_registry.behavior_class_for_declaration(&spec.owner) {
            let fixed_descriptor = self.register_fixed_data_descriptor(spec, class)?;
            self.data_registry
                .register_declaration(spec.owner.clone(), class, components, fixed_descriptor)
                .map_err(|error| RuntimeError::Internal(error.into()))?;
            return Ok(class);
        }

        let module = self
            .module_registry
            .get(&spec.owner.module)
            .map(|record| record.object)
            .or_else(|| self.entry_module())
            .or_else(|| self.universe_module())
            .ok_or_else(|| RuntimeError::Internal(format!("data declaration module {} is not materialized", spec.owner.module)))?;
        let name_sym = self.interner.intern(&spec.owner.name);
        let primordial_class = if spec.owner.module.project.is_universe() && spec.owner.name.as_ref() == "SelectorPattern" {
            let class_id = self.universe.classes.selector_pattern_class;
            let meta_id = self.heap.class(class_id).class;
            let meta_sym = self.interner.intern(&format!("{}.class", spec.owner.name));
            self.heap.class_mut(class_id).defining_module = Some(spec.owner.module.clone());
            self.heap.class_mut(meta_id).defining_module = Some(spec.owner.module.clone());
            self.classes.insert(super::ClassKey { module, name: name_sym }, class_id);
            self.classes.insert(super::ClassKey { module, name: meta_sym }, meta_id);
            if let Some(declaration) = self.typing_registry.declaration_identity(&spec.owner.module, &spec.owner.name).cloned() {
                self.typing_registry.register_nominal_binding(declaration, class_id);
            }
            Some(class_id)
        } else {
            None
        };
        let class_id = if let Some(class_id) = primordial_class {
            class_id
        } else {
            self.consume_artifact_preallocated_class(module, name_sym, Some(self.universe.classes.data_class))?
                .unwrap_or_else(|| self.create_class(module, &spec.owner.name, Some(self.universe.classes.data_class)))
        };
        self.heap.class_mut(class_id).stratum = crate::heap::InstanceStratum::Value;
        self.heap.class_mut(class_id).native_repr = true;
        let class_id = self.data_registry.register_behavior_class(spec.owner.clone(), class_id);
        let fixed_descriptor = self.register_fixed_data_descriptor(spec, class_id)?;
        self.data_registry
            .register_declaration(spec.owner.clone(), class_id, components, fixed_descriptor)
            .map_err(|error| RuntimeError::Internal(error.into()))?;

        for comp in spec.components.iter() {
            // An explicitly underscored component names storage directly and
            // does not declare a behavioral getter.
            if comp.local_name.starts_with('_') {
                continue;
            }
            let logical_index = comp.logical_index;
            let getter_name = &comp.local_name;
            let sig_str = crate::method::make_signature(getter_name, crate::method::SignatureKind::Getter);
            let selector_sym = self.interner.intern(&sig_str);

            let mut chunk = crate::chunk::Chunk::new();
            chunk.add_instruction(crate::bytecode::Bytecode::GetLocal(0), telos_common::range::EmptySourceRange);
            chunk.add_instruction(
                crate::bytecode::Bytecode::GetDataComponent(logical_index as u16),
                telos_common::range::EmptySourceRange,
            );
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
                lexical_class: Some(class_id),
                super_anchor: Some(class_id),
                foreign_receiver_guard: None,
                needs_intrinsic_context: false,
                intrinsic_context: None,
                bilateral_capture: None,
            })));

            #[cfg(feature = "runtime-counters")]
            self.heap.generated_getters.insert(closure_ref, ());

            let method = crate::method::MethodObject::new(
                crate::method::Signature::new(selector_sym, crate::method::SignatureKind::Getter, 0),
                crate::method::MethodKind::Closure(closure_ref),
                Some(class_id),
            );
            let method_ref = self.heap.alloc(Object::Method(Box::new(method)));
            self.heap.class_mut(class_id).methods.insert(selector_sym, method_ref);
        }
        if !spec.components.is_empty() {
            self.publish_dispatch_class(class_id);
        }

        Ok(class_id)
    }

    fn register_fixed_data_descriptor(
        &mut self,
        spec: &DataDeclarationLoweringSpec,
        behavior_class: ClassId,
    ) -> Result<Option<RuntimeDataDescriptorId>, RuntimeError> {
        let Some(layout_spec) = &spec.layout else {
            return Ok(self.data_registry.declaration(&spec.owner).and_then(|declaration| declaration.fixed_descriptor));
        };

        let component_slots = (0..spec.components.len()).map(|index| index as u32).collect::<Vec<_>>().into_boxed_slice();
        let (layout_id, represented_slots) = self.compose_represented_data_layout(&spec.owner, layout_spec, Some(&component_slots), None)?;
        let layout = self
            .heap
            .product_layouts
            .get(layout_id)
            .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
        if layout.components.len() != spec.components.len() || spec.components.iter().any(|component| layout.component(component.logical_index).is_none()) {
            return Err(RuntimeError::Internal("data declaration layout does not match its component schema".into()));
        }

        if let Some(descriptor_id) = self.data_registry.descriptor_by_declaration(&spec.owner) {
            let descriptor = self
                .data_registry
                .descriptor(descriptor_id)
                .ok_or_else(|| RuntimeError::Internal("registered data declaration has no descriptor".into()))?;
            if descriptor.behavior_class != behavior_class
                || descriptor.layout != layout_id
                || descriptor.component_slots.as_deref() != Some(component_slots.as_ref())
            {
                return Err(RuntimeError::Internal("data declaration layout changed after registration".into()));
            }
            self.data_registry.set_descriptor_represented_slots(descriptor_id, represented_slots);
            return Ok(Some(descriptor_id));
        }

        let descriptor_id = self
            .data_registry
            .register_with_component_slots(spec.owner.clone(), behavior_class, None, layout_id, Some(component_slots));
        self.data_registry.set_descriptor_represented_slots(descriptor_id, represented_slots);
        Ok(Some(descriptor_id))
    }

    /// Constructs a fixed registered `data` declaration from source-owned
    /// component names. The declaration schema, field set, and descriptor
    /// layout are validated before generic product construction is used.
    pub(crate) fn construct_registered_data_named<'a>(
        &mut self,
        owner: &telos_semantic::identity::DeclarationId,
        fields: impl IntoIterator<Item = (&'a str, Value)>,
    ) -> Result<Value, RuntimeError> {
        let fields = fields.into_iter().collect::<Vec<_>>();
        let original_stack_len = self.stack.len();
        self.stack.extend(fields.iter().map(|(_, value)| *value));
        let result = (|| {
            let declaration = self
                .data_registry
                .declaration(owner)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal(format!("data declaration {owner:?} is not registered")))?;
            let descriptor_id = declaration
                .fixed_descriptor
                .ok_or_else(|| RuntimeError::Internal(format!("data declaration {owner:?} has no fixed layout")))?;
            let descriptor = self
                .data_registry
                .descriptor(descriptor_id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal("registered data declaration has no descriptor".into()))?;
            if descriptor.semantic_owner != declaration.owner || descriptor.behavior_class != declaration.behavior_class {
                return Err(RuntimeError::Internal(
                    "data declaration descriptor does not match its registered schema".into(),
                ));
            }

            let expected_slots = (0..declaration.components.len()).map(|index| index as u32).collect::<Vec<_>>();
            if descriptor.component_slots.as_deref() != Some(expected_slots.as_slice()) {
                return Err(RuntimeError::Internal(
                    "data declaration descriptor component mapping does not match its schema".into(),
                ));
            }
            let layout = self
                .heap
                .product_layouts
                .get(descriptor.layout)
                .ok_or_else(|| RuntimeError::Internal("data declaration descriptor layout is not registered".into()))?;
            if layout.components.len() != declaration.components.len()
                || declaration
                    .components
                    .iter()
                    .any(|component| layout.component(component.logical_index).is_none())
            {
                return Err(RuntimeError::Internal("data declaration descriptor layout does not match its schema".into()));
            }

            let mut components = vec![Value::nil(); declaration.components.len()];
            let mut seen = vec![false; declaration.components.len()];
            for &(name, value) in &fields {
                let component = declaration
                    .components
                    .iter()
                    .find(|component| component.local_name.as_ref() == name)
                    .ok_or_else(|| RuntimeError::Internal(format!("unknown data component `{name}` for {owner:?}")))?;
                let index = component.logical_index as usize;
                if std::mem::replace(&mut seen[index], true) {
                    return Err(RuntimeError::Internal(format!("duplicate data component `{name}` for {owner:?}")));
                }
                components[index] = value;
            }
            if seen.iter().any(|present| !present) {
                let missing = declaration
                    .components
                    .iter()
                    .find(|component| !seen[component.logical_index as usize])
                    .map_or("<unknown>", |component| component.local_name.as_ref());
                return Err(RuntimeError::Internal(format!("missing data component `{missing}` for {owner:?}")));
            }

            self.construct_data_value(descriptor_id, components)
        })();
        self.stack.truncate(original_stack_len);
        result
    }

    /// Resolves and interns a RuntimeDataDescriptorId from a lowering spec.
    pub fn get_or_bind_data_descriptor(
        &mut self,
        spec: &crate::modules::semantic_lowering::DataConstructionLoweringSpec,
    ) -> Result<RuntimeDataDescriptorId, RuntimeError> {
        let base = self
            .data_registry
            .behavior_class_for_declaration(&spec.constructor.owner)
            .ok_or_else(|| RuntimeError::Internal("unregistered data declaration".into()))?;
        let env_id = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY);
        self.install_data_storage_representations(&spec.constructor.owner)?;
        let exact_type = self.data_spec_exact_type(spec, env_id)?;
        let component_slots = Some(spec.component_to_logical.clone());
        let (layout_id, represented_slots) =
            self.compose_represented_data_layout(&spec.constructor.owner, &spec.layout, component_slots.as_deref(), Some(exact_type))?;
        let base_descriptor = self
            .data_registry
            .descriptor_by_declaration(&spec.constructor.owner)
            .and_then(|id| self.data_registry.descriptor(id))
            .cloned();
        let is_nominal_base_type = match exact_type {
            RuntimeTypeRef::Base { pool, node } => self
                .typing_registry
                .get_pool(pool)
                .and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                .is_some_and(|ty| matches!(ty.form, telos_type_meta::type_node::TypeNode::Nominal { .. })),
            RuntimeTypeRef::Overlay(_) => false,
        };
        let descriptor = if is_nominal_base_type && let Some(base_descriptor) = base_descriptor {
            self.data_registry.bind_nominal_type(base_descriptor.runtime_id, exact_type);
            self.data_registry
                .set_descriptor_represented_slots(base_descriptor.runtime_id, represented_slots);
            base_descriptor.runtime_id
        } else {
            let descriptor = self
                .data_registry
                .intern_exact_with_component_slots(
                    crate::data::RuntimeDataSpecialization {
                        semantic_owner: spec.constructor.owner.clone(),
                        behavior_class: base,
                        exact_type,
                        layout: layout_id,
                        component_slots,
                    },
                    &self.runtime_typing_context,
                    &self.typing_registry,
                )
                .map_err(|message| RuntimeError::Internal(message.into()))?;
            self.data_registry.set_descriptor_represented_slots(descriptor, represented_slots);
            descriptor
        };
        Ok(descriptor)
    }

    /// Installs (or reuses) the exact metadata bundle of a source-lowered data
    /// construction and returns its pool. `None` means the construction was
    /// materialized from an artifact and its recipe already names an
    /// installed pool.
    pub(crate) fn data_spec_exact_pool(
        &mut self,
        spec: &crate::modules::semantic_lowering::DataConstructionLoweringSpec,
    ) -> Result<Option<MetadataPoolId>, RuntimeError> {
        let Some(exact_type_metadata) = spec.exact_type.as_ref() else {
            return Ok(None);
        };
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
        Ok(Some(pool))
    }

    pub(super) fn instantiate_in_environment(
        &mut self,
        recipe: crate::typing::RuntimeTypeRecipe,
        environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    ) -> Result<RuntimeTypeRef, RuntimeError> {
        let env = self
            .runtime_type_environments
            .get(environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("missing active runtime type environment".into()))?;
        crate::typing::instantiate_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("generic data type could not be instantiated".into()))
    }

    /// Exact runtime type of a data construction contract instantiated under
    /// `environment`. Interception uses this to close a caller `Message<A, R>`
    /// under the initiating activation's environment before it escapes.
    pub(crate) fn data_spec_exact_type(
        &mut self,
        spec: &crate::modules::semantic_lowering::DataConstructionLoweringSpec,
        environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    ) -> Result<RuntimeTypeRef, RuntimeError> {
        let type_recipe = match self.data_spec_exact_pool(spec)? {
            // Source-compiled lowering carries a private exact metadata bundle;
            // its first runtime root is the construction's type.
            Some(pool) => {
                let node = spec
                    .exact_type
                    .as_ref()
                    .and_then(|bundle| bundle.runtime_roots.first())
                    .ok_or_else(|| RuntimeError::Internal("missing exact data type".into()))?
                    .form;
                let base_type = RuntimeTypeRef::Base { pool, node };
                match spec.type_recipe {
                    crate::typing::RuntimeTypeRecipe::Closed(_) => crate::typing::RuntimeTypeRecipe::Closed(base_type),
                    crate::typing::RuntimeTypeRecipe::Template(_) => crate::typing::RuntimeTypeRecipe::Template(base_type),
                }
            }
            // Source-free executable materialization has already relocated the
            // validated portable type recipe against installed P7 metadata.
            None => spec.type_recipe,
        };
        self.instantiate_in_environment(type_recipe, environment)
    }

    /// One split index (`A` or `R`) of a checked caller contract,
    /// instantiated under `environment`. Exact-bundle handles are rebound to
    /// the installed bundle; no `Message` type is built or inspected.
    pub(crate) fn checked_site_index_type(
        &mut self,
        site: &crate::chunk::CheckedCallSiteSpec,
        recipe: crate::typing::RuntimeTypeRecipe,
        environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    ) -> Result<RuntimeTypeRef, RuntimeError> {
        use crate::typing::RuntimeTypeRecipe;
        let recipe = match self.data_spec_exact_pool(&site.message_construction)? {
            Some(pool) => {
                let rebind = |ty: RuntimeTypeRef| match ty {
                    RuntimeTypeRef::Base {
                        pool: crate::chunk::EXACT_BUNDLE_PLACEHOLDER_POOL,
                        node,
                    } => Ok(RuntimeTypeRef::Base { pool, node }),
                    _ => Err(RuntimeError::Internal(
                        "checked caller contract index is not in its exact Message bundle".into(),
                    )),
                };
                match recipe {
                    RuntimeTypeRecipe::Closed(ty) => RuntimeTypeRecipe::Closed(rebind(ty)?),
                    RuntimeTypeRecipe::Template(ty) => RuntimeTypeRecipe::Template(rebind(ty)?),
                }
            }
            None => recipe,
        };
        self.instantiate_in_environment(recipe, environment)
    }

    /// Constructs a runtime Value for a data instance using raw arguments and an argument-to-component mapping.
    pub fn construct_data_value_with_mapping(
        &mut self,
        descriptor_id: RuntimeDataDescriptorId,
        argument_to_component: &[u32],
        arguments: Vec<Value>,
    ) -> Result<Value, RuntimeError> {
        self.construct_data_value_with_mapping_slice(descriptor_id, argument_to_component, &arguments)
    }

    /// Constructs a runtime Value for a data instance from a borrowed argument slice and mapping,
    /// avoiding host `Vec` allocations for small arities (`<= 8`).
    pub fn construct_data_value_with_mapping_slice(
        &mut self,
        descriptor_id: RuntimeDataDescriptorId,
        argument_to_component: &[u32],
        arguments: &[Value],
    ) -> Result<Value, RuntimeError> {
        let len = arguments.len();
        if len != argument_to_component.len() {
            return Err(RuntimeError::Internal("data argument mapping arity mismatch".into()));
        }
        if len <= 8 {
            let mut components = [Value::nil(); 8];
            let mut seen = [false; 8];
            for (&argument, &index) in arguments.iter().zip(argument_to_component.iter()) {
                let slot = index as usize;
                if slot >= len || seen[slot] {
                    return Err(RuntimeError::Internal("invalid data argument mapping".into()));
                }
                seen[slot] = true;
                components[slot] = argument;
            }
            return self.construct_data_value_from_slice(descriptor_id, &components[..len]);
        }
        let mut components = vec![Value::nil(); len];
        let mut seen = vec![false; len];
        for (&argument, &index) in arguments.iter().zip(argument_to_component.iter()) {
            let slot = index as usize;
            if slot >= len || seen[slot] {
                return Err(RuntimeError::Internal("invalid data argument mapping".into()));
            }
            seen[slot] = true;
            components[slot] = argument;
        }
        self.construct_data_value_from_slice(descriptor_id, &components)
    }

    /// Binds a canonical, exported exact data type to a VM-local descriptor and constructs the value.
    pub fn construct_data_from_spec(
        &mut self,
        spec: &crate::modules::semantic_lowering::DataConstructionLoweringSpec,
        arguments: Vec<Value>,
    ) -> Result<Value, RuntimeError> {
        let descriptor = self.get_or_bind_data_descriptor(spec)?;
        self.construct_data_value_with_mapping_slice(descriptor, &spec.argument_to_component, &arguments)
    }

    /// Constructs a runtime Value for a data instance.
    pub fn construct_data_value(&mut self, descriptor_id: RuntimeDataDescriptorId, components: Vec<Value>) -> Result<Value, RuntimeError> {
        self.construct_data_value_from_slice(descriptor_id, &components)
    }

    /// Constructs a runtime Value for a data instance from a borrowed component slice.
    pub fn construct_data_value_from_slice(&mut self, descriptor_id: RuntimeDataDescriptorId, components: &[Value]) -> Result<Value, RuntimeError> {
        let desc = self
            .data_registry
            .descriptor(descriptor_id)
            .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
        let layout = self
            .heap
            .product_layouts
            .get(desc.layout)
            .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;

        if components.len() != layout.components.len() {
            return Err(RuntimeError::Internal("data component count does not match layout".into()));
        }
        if layout.is_nullary() {
            return Ok(Value::data_singleton(descriptor_id));
        }
        let storage = ProductStorage::from_values(desc.layout, layout, components).map_err(|e| RuntimeError::Internal(e.into()))?;

        let data_obj = crate::heap::DataObject::new(descriptor_id, storage);
        let data_ref = self.heap.alloc(Object::Data(Box::new(data_obj)));
        crate::vm_counter!(self, product.data_object_alloc);
        Ok(Value::obj(data_ref))
    }
}

pub(crate) struct RepresentedDataRead {
    pub(crate) data_obj: crate::heap::ObjRef,
    pub(crate) descriptor: RuntimeDataDescriptorId,
    pub(crate) layout: crate::product::ProductLayoutId,
    pub(crate) product_slot: u32,
    pub(crate) rep_id: crate::vm::RuntimeRepresentationId,
    pub(crate) exact_physical: RuntimeTypeRef,
}

pub(crate) enum DataSlotAccess {
    Value(Value),
    Represented(RepresentedDataRead),
}

impl VM {
    /// Single-pass lookup + load (or represented-read descriptor) for declaration-ordinal Data components.
    #[inline]
    pub(crate) fn read_data_component_or_represented(&self, receiver: Value, logical_index: u32) -> Result<DataSlotAccess, RuntimeError> {
        if receiver.as_data_singleton().is_some() {
            return Err(RuntimeError::Internal("data singleton has no components".into()));
        }

        if let Some(obj_ref) = receiver.as_obj()
            && let Object::Data(data_obj) = self.heap.get(obj_ref)
        {
            let desc = self
                .data_registry
                .descriptor(data_obj.descriptor)
                .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
            let layout = self
                .heap
                .product_layouts
                .get(desc.layout)
                .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
            let component_index = desc
                .component_slots
                .as_ref()
                .and_then(|slots| slots.get(logical_index as usize).copied())
                .or_else(|| desc.component_slots.is_none().then_some(logical_index))
                .ok_or_else(|| RuntimeError::Internal("unknown fixed data component".into()))?;
            if let Some(Some((rep_id, exact_physical))) = desc.represented_slots.as_ref().and_then(|slots| slots.get(component_index as usize).copied()) {
                return Ok(DataSlotAccess::Represented(RepresentedDataRead {
                    data_obj: obj_ref,
                    descriptor: data_obj.descriptor,
                    layout: data_obj.storage.layout_id(),
                    product_slot: component_index,
                    rep_id,
                    exact_physical,
                }));
            }
            let val = data_obj
                .storage
                .load_component(layout, component_index)
                .map_err(|e| RuntimeError::Internal(e.into()))?;
            return Ok(DataSlotAccess::Value(val));
        }

        Err(RuntimeError::Type {
            expected: "data object",
            found: receiver.type_name(),
        })
    }

    /// Single-pass lookup + load (or represented-read descriptor) for exact product slots (Data, Pack, or structural Record).
    pub(crate) fn read_data_product_slot_or_represented(&self, receiver: Value, logical_index: u32) -> Result<DataSlotAccess, RuntimeError> {
        if receiver.as_data_singleton().is_some() {
            return Err(RuntimeError::Internal("data singleton has no components".into()));
        }

        if let Some(view) = self.tuple_view_value(receiver) {
            let index = logical_index as usize;
            let positional_len = view.positional_len();
            let val = if index < positional_len {
                view.get_positional(index)
                    .ok_or_else(|| RuntimeError::Internal("unknown exact Pack positional product slot".into()))?
            } else {
                view.get_labeled_value(index - positional_len)
                    .ok_or_else(|| RuntimeError::Internal("unknown exact Pack labeled product slot".into()))?
            };
            return Ok(DataSlotAccess::Value(val));
        }

        if let Some(view) = self.record_view_value(receiver) {
            let val = view
                .logical_value_at(logical_index as usize)
                .ok_or_else(|| RuntimeError::Internal("unknown exact Record product slot".into()))?;
            return Ok(DataSlotAccess::Value(val));
        }

        if let Some(obj_ref) = receiver.as_obj()
            && let Object::Data(data_obj) = self.heap.get(obj_ref)
        {
            let desc = self
                .data_registry
                .descriptor(data_obj.descriptor)
                .ok_or_else(|| RuntimeError::Internal("unknown data descriptor".into()))?;
            let layout = self
                .heap
                .product_layouts
                .get(desc.layout)
                .ok_or_else(|| RuntimeError::Internal("unknown product layout".into()))?;
            if layout.component(logical_index).is_none() {
                return Err(RuntimeError::Internal("unknown exact data product slot".into()));
            }
            if let Some(Some((rep_id, exact_physical))) = desc.represented_slots.as_ref().and_then(|slots| slots.get(logical_index as usize).copied()) {
                return Ok(DataSlotAccess::Represented(RepresentedDataRead {
                    data_obj: obj_ref,
                    descriptor: data_obj.descriptor,
                    layout: data_obj.storage.layout_id(),
                    product_slot: logical_index,
                    rep_id,
                    exact_physical,
                }));
            }
            let val = data_obj
                .storage
                .load_component(layout, logical_index)
                .map_err(|e| RuntimeError::Internal(e.into()))?;
            return Ok(DataSlotAccess::Value(val));
        }

        Err(RuntimeError::Type {
            expected: "data object, Pack, or Record",
            found: receiver.type_name(),
        })
    }

    /// Loads a component from a DataObject or DataSingleton.
    pub fn get_data_component(&self, receiver: Value, logical_index: u32) -> Result<Value, RuntimeError> {
        match self.read_data_component_or_represented(receiver, logical_index)? {
            DataSlotAccess::Value(val) => Ok(val),
            DataSlotAccess::Represented(_) => Err(RuntimeError::Internal(
                "represented data component cannot be read synchronously without Rep.read".into(),
            )),
        }
    }

    /// Loads an exact specialization-local product slot without interpreting
    /// its index as a declaration component ordinal.
    ///
    /// Closed first-class Packs use the same logical product coordinate:
    /// positionals precede labeled entries in their canonical shape. This lets
    /// semantic Pack-label projection bypass selector dispatch without adding a
    /// second representation-specific bytecode.
    pub fn get_data_product_slot(&self, receiver: Value, logical_index: u32) -> Result<Value, RuntimeError> {
        match self.read_data_product_slot_or_represented(receiver, logical_index)? {
            DataSlotAccess::Value(val) => Ok(val),
            DataSlotAccess::Represented(_) => Err(RuntimeError::Internal(
                "represented data product slot cannot be read synchronously without Rep.read".into(),
            )),
        }
    }
}

#[cfg(test)]
mod physical_slot_repr_tests {
    use super::*;
    use crate::product::{ProductComponentSpec, ProductLayoutId, ProductLayoutSpec, ProductSlotRepr, ProductStorage};
    use crate::typing::overlay::RuntimeOverlayTypeNode;

    fn exact_nominal(vm: &mut VM, class: ClassId) -> RuntimeTypeRef {
        vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class })
    }

    #[test]
    fn exact_physical_types_select_only_supported_packed_product_slots() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let bool_class = vm.universe.classes.bool_class;
        let symbol_class = vm.universe.classes.symbol_class;
        let int_class = vm.universe.classes.int_class;
        let float = exact_nominal(&mut vm, float_class);
        let bool_ = exact_nominal(&mut vm, bool_class);
        let symbol = exact_nominal(&mut vm, symbol_class);
        let int = exact_nominal(&mut vm, int_class);

        assert_eq!(vm.product_slot_repr_for_physical_type(float), ProductSlotRepr::Float64);
        assert_eq!(vm.product_slot_repr_for_physical_type(bool_), ProductSlotRepr::Bool);
        assert_eq!(vm.product_slot_repr_for_physical_type(symbol), ProductSlotRepr::Symbol);
        assert_eq!(vm.product_slot_repr_for_physical_type(int), ProductSlotRepr::Value);
    }

    #[test]
    fn physical_type_overrides_preserve_other_components_and_rebuild_word_widths() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let float = exact_nominal(&mut vm, float_class);
        let logical_layout = ProductLayoutSpec::new(vec![
            ProductComponentSpec {
                logical_index: 0,
                repr: ProductSlotRepr::Value,
            },
            ProductComponentSpec {
                logical_index: 1,
                repr: ProductSlotRepr::Value,
            },
            ProductComponentSpec {
                logical_index: 2,
                repr: ProductSlotRepr::Symbol,
            },
        ]);

        let layout_spec = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(1, float)])
            .expect("physical override applies to a declared logical component");
        assert_eq!(
            layout_spec.components.as_ref(),
            &[
                ProductComponentSpec {
                    logical_index: 0,
                    repr: ProductSlotRepr::Value,
                },
                ProductComponentSpec {
                    logical_index: 1,
                    repr: ProductSlotRepr::Float64,
                },
                ProductComponentSpec {
                    logical_index: 2,
                    repr: ProductSlotRepr::Symbol,
                },
            ]
        );

        let layout = layout_spec.build_layout().expect("composed layout is valid");
        assert_eq!(layout.word_len, 4);
        assert_eq!(layout.component(0).map(|component| component.word_offset), Some(0));
        assert_eq!(layout.component(1).map(|component| component.word_offset), Some(2));
        assert_eq!(layout.component(2).map(|component| component.word_offset), Some(3));
    }

    #[test]
    fn composed_physical_layout_round_trips_packed_values_and_traced_value_slot() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let bool_class = vm.universe.classes.bool_class;
        let symbol_class = vm.universe.classes.symbol_class;
        let object_class = vm.universe.classes.object_class;
        let float = exact_nominal(&mut vm, float_class);
        let bool_ = exact_nominal(&mut vm, bool_class);
        let symbol = exact_nominal(&mut vm, symbol_class);
        let object = exact_nominal(&mut vm, object_class);
        let logical_layout = ProductLayoutSpec::new(
            (0..4)
                .map(|logical_index| ProductComponentSpec {
                    logical_index,
                    repr: ProductSlotRepr::Value,
                })
                .collect(),
        );

        let physical_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, float), (1, bool_), (2, symbol), (3, object)])
            .expect("physical types compose with the logical product layout")
            .build_layout()
            .expect("composed physical layout is valid");

        assert_eq!(
            physical_layout.components.iter().map(|component| component.repr).collect::<Vec<_>>(),
            [ProductSlotRepr::Float64, ProductSlotRepr::Bool, ProductSlotRepr::Symbol, ProductSlotRepr::Value],
        );
        assert_eq!(physical_layout.word_len, 5);
        assert_eq!(physical_layout.value_slot_offsets(), &[3]);

        let traced_value = vm.alloc_string_value("traced product component".to_owned());
        let traced_ref = traced_value.as_obj().expect("string value is heap allocated");
        let values = [Value::float(3.5), Value::bool(true), Value::symbol(crate::interner::Symbol(41)), traced_value];
        let storage = ProductStorage::from_values(ProductLayoutId(0), &physical_layout, &values).expect("values encode under the P-derived layout");

        assert_eq!(storage.word_len(), 5);
        assert_eq!(storage.load_component(&physical_layout, 0), Ok(values[0]));
        assert_eq!(storage.load_component(&physical_layout, 1), Ok(values[1]));
        assert_eq!(storage.load_component(&physical_layout, 2), Ok(values[2]));
        assert_eq!(storage.load_component(&physical_layout, 3), Ok(values[3]));
        let (payload, meta) = traced_value.raw_words();
        assert_eq!(&storage.words()[3..5], &[payload, meta]);
        assert_eq!(
            vm.heap.as_string(traced_ref).expect("traced object remains in the heap").value(),
            "traced product component"
        );
    }

    #[test]
    fn exact_physical_layouts_register_and_round_trip_independently() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let object_class = vm.universe.classes.object_class;
        let float = exact_nominal(&mut vm, float_class);
        let object = exact_nominal(&mut vm, object_class);
        let logical_schema = ProductLayoutSpec::new(vec![ProductComponentSpec {
            logical_index: 0,
            repr: ProductSlotRepr::Value,
        }]);

        let float_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_schema, [(0, float)])
            .expect("exact Float physical type applies to the logical component")
            .build_layout()
            .expect("Float physical layout is valid");
        let object_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_schema, [(0, object)])
            .expect("exact Object physical type applies to the logical component")
            .build_layout()
            .expect("Object physical layout is valid");

        let float_layout_id = vm.heap.product_layouts.register(float_layout.clone());
        let object_layout_id = vm.heap.product_layouts.register(object_layout.clone());

        assert_ne!(float_layout_id, object_layout_id);
        assert_eq!(vm.heap.product_layouts.get(float_layout_id), Some(&float_layout));
        assert_eq!(vm.heap.product_layouts.get(object_layout_id), Some(&object_layout));
        assert_eq!(float_layout.component(0).map(|component| component.repr), Some(ProductSlotRepr::Float64));
        assert_eq!(object_layout.component(0).map(|component| component.repr), Some(ProductSlotRepr::Value));
        assert_eq!(float_layout.word_len, 1);
        assert_eq!(object_layout.word_len, 2);
        assert!(float_layout.value_slot_offsets().is_empty());
        assert_eq!(object_layout.value_slot_offsets(), &[0]);

        let float_value = Value::float(3.5);
        let object_value = vm.alloc_string_value("object-backed physical slot".to_owned());
        let float_storage =
            ProductStorage::from_values(float_layout_id, &float_layout, &[float_value]).expect("Float value encodes in the registered Float64 layout");
        let object_storage =
            ProductStorage::from_values(object_layout_id, &object_layout, &[object_value]).expect("Object value encodes in the registered Value layout");

        assert_eq!(float_storage.layout_id(), float_layout_id);
        assert_eq!(object_storage.layout_id(), object_layout_id);
        assert_eq!(float_storage.load_component(&float_layout, 0), Ok(float_value));
        assert_eq!(object_storage.load_component(&object_layout, 0), Ok(object_value));
    }

    #[test]
    fn p_derived_value_slot_traces_reference_for_logical_bool_component() {
        let mut vm = VM::new_kernel();
        let bool_class = vm.universe.classes.bool_class;
        let object_class = vm.universe.classes.object_class;
        let logical_bool = exact_nominal(&mut vm, bool_class);
        let physical_object = exact_nominal(&mut vm, object_class);
        assert_eq!(vm.product_slot_repr_for_physical_type(logical_bool), ProductSlotRepr::Bool);

        let logical_layout = ProductLayoutSpec::new(vec![ProductComponentSpec {
            logical_index: 0,
            repr: ProductSlotRepr::Bool,
        }]);
        let physical_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, physical_object)])
            .expect("Object physical type overrides the logical Bool slot")
            .build_layout()
            .expect("physical product layout is valid");
        assert_eq!(physical_layout.component(0).map(|component| component.repr), Some(ProductSlotRepr::Value));
        assert_eq!(physical_layout.value_slot_offsets(), &[0]);

        let layout_id = vm.heap.product_layouts.register(physical_layout.clone());
        let owner = telos_modules::DeclarationId::new(telos_modules::ModuleId::universe_root(), "BoolBackedByObject".into());
        let descriptor = vm.data_registry.register(owner, object_class, None, layout_id);
        let physical_value = vm.alloc_string_value("physical reference for logical bool".to_owned());
        let physical_ref = physical_value.as_obj().expect("physical Object value is a heap reference");
        let storage = ProductStorage::from_values(layout_id, &physical_layout, &[physical_value]).expect("physical reference fits the Value slot");
        let data_ref = vm.heap.alloc_data(descriptor, storage);

        vm.push_root_for_test(Value::obj(data_ref));
        vm.force_gc();

        assert!(vm.heap.as_data(data_ref).is_some(), "rooted product survives collection");
        assert_eq!(
            vm.heap.as_data(data_ref).unwrap().storage.load_component(&physical_layout, 0),
            Ok(physical_value),
        );
        assert_eq!(
            vm.heap
                .as_string(physical_ref)
                .expect("P-derived Value slot traces the physical reference")
                .value(),
            "physical reference for logical bool",
        );

        vm.pop_root_for_test();
        vm.force_gc();
        assert!(vm.heap.try_get(data_ref).is_none());
        assert!(vm.heap.try_get(physical_ref).is_none());
    }

    #[test]
    fn packed_physical_slot_drops_logical_reference_from_gc_mask() {
        let mut vm = VM::new_kernel();
        let object_class = vm.universe.classes.object_class;
        let bool_class = vm.universe.classes.bool_class;
        let logical_object = exact_nominal(&mut vm, object_class);
        let physical_bool = exact_nominal(&mut vm, bool_class);
        assert_eq!(vm.product_slot_repr_for_physical_type(logical_object), ProductSlotRepr::Value);

        let logical_layout = ProductLayoutSpec::new(vec![ProductComponentSpec {
            logical_index: 0,
            repr: ProductSlotRepr::Value,
        }]);
        let physical_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, physical_bool)])
            .expect("Bool physical type overrides the logical Object slot")
            .build_layout()
            .expect("physical product layout is valid");
        assert_eq!(physical_layout.component(0).map(|component| component.repr), Some(ProductSlotRepr::Bool));
        assert!(physical_layout.value_slot_offsets().is_empty());

        let layout_id = vm.heap.product_layouts.register(physical_layout.clone());
        let owner = telos_modules::DeclarationId::new(telos_modules::ModuleId::universe_root(), "ObjectBackedByBool".into());
        let descriptor = vm.data_registry.register(owner, object_class, None, layout_id);
        let logical_reference = vm.alloc_string_value("logical reference not stored in physical layout".to_owned());
        let logical_ref = logical_reference.as_obj().expect("logical Object reference is heap allocated");
        let storage = ProductStorage::from_values(layout_id, &physical_layout, &[Value::bool(true)]).expect("Bool fits the P-derived packed slot");
        let data_ref = vm.heap.alloc_data(descriptor, storage);

        vm.push_root_for_test(Value::obj(data_ref));
        vm.force_gc();

        assert!(vm.heap.as_data(data_ref).is_some(), "rooted product survives collection");
        assert_eq!(
            vm.heap.as_data(data_ref).unwrap().storage.load_component(&physical_layout, 0),
            Ok(Value::bool(true)),
        );
        assert!(
            vm.heap.as_string(logical_ref).is_none(),
            "physical Bool slot is not a GC Value root for the logical Object component"
        );

        vm.pop_root_for_test();
        vm.force_gc();
        assert!(vm.heap.try_get(data_ref).is_none());
    }

    #[test]
    fn composed_physical_layout_rejects_mismatched_scalar_values() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let bool_class = vm.universe.classes.bool_class;
        let symbol_class = vm.universe.classes.symbol_class;
        let float = exact_nominal(&mut vm, float_class);
        let bool_ = exact_nominal(&mut vm, bool_class);
        let symbol = exact_nominal(&mut vm, symbol_class);
        let logical_layout = ProductLayoutSpec::new(
            (0..3)
                .map(|logical_index| ProductComponentSpec {
                    logical_index,
                    repr: ProductSlotRepr::Value,
                })
                .collect(),
        );
        let physical_layout = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, float), (1, bool_), (2, symbol)])
            .expect("physical scalar types compose with the logical layout")
            .build_layout()
            .expect("composed scalar layout is valid");
        let layout_id = ProductLayoutId(0);

        assert_eq!(
            ProductStorage::from_values(
                layout_id,
                &physical_layout,
                &[Value::int(1), Value::bool(true), Value::symbol(crate::interner::Symbol(41))],
            )
            .expect_err("Float64 slots reject non-float values"),
            "expected Float for Float64 component slot"
        );
        assert_eq!(
            ProductStorage::from_values(
                layout_id,
                &physical_layout,
                &[Value::float(1.5), Value::int(2), Value::symbol(crate::interner::Symbol(41))],
            )
            .expect_err("Bool slots reject non-bool values"),
            "expected Bool for Bool component slot"
        );
        assert_eq!(
            ProductStorage::from_values(layout_id, &physical_layout, &[Value::float(1.5), Value::bool(true), Value::int(3)],)
                .expect_err("Symbol slots reject non-symbol values"),
            "expected Symbol for Symbol component slot"
        );
    }

    #[test]
    fn physical_type_overrides_rebuild_value_slot_gc_mask_in_both_directions() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let object_class = vm.universe.classes.object_class;
        let float = exact_nominal(&mut vm, float_class);
        let object = exact_nominal(&mut vm, object_class);
        let logical_layout = ProductLayoutSpec::new(vec![
            ProductComponentSpec {
                logical_index: 0,
                repr: ProductSlotRepr::Value,
            },
            ProductComponentSpec {
                logical_index: 1,
                repr: ProductSlotRepr::Bool,
            },
        ]);

        let layout_spec = vm
            .compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, float), (1, object)])
            .expect("both physical overrides target declared logical components");
        let layout = layout_spec.build_layout().expect("composed layout is valid");

        assert_eq!(layout.word_len, 3);
        assert_eq!(layout.component(0).map(|component| component.word_offset), Some(0));
        assert_eq!(layout.component(0).map(|component| component.repr), Some(ProductSlotRepr::Float64));
        assert_eq!(layout.component(1).map(|component| component.word_offset), Some(1));
        assert_eq!(layout.component(1).map(|component| component.repr), Some(ProductSlotRepr::Value));
        assert_eq!(layout.value_slot_offsets(), &[1]);
    }

    #[test]
    fn physical_type_overrides_reject_duplicate_and_out_of_range_indexes() {
        let mut vm = VM::new_kernel();
        let float_class = vm.universe.classes.float_class;
        let float = exact_nominal(&mut vm, float_class);
        let logical_layout = ProductLayoutSpec::new(vec![
            ProductComponentSpec {
                logical_index: 0,
                repr: ProductSlotRepr::Value,
            },
            ProductComponentSpec {
                logical_index: 1,
                repr: ProductSlotRepr::Value,
            },
        ]);

        assert_eq!(
            vm.compose_product_layout_with_physical_type_overrides(&logical_layout, [(0, float), (0, float)])
                .expect_err("duplicate overrides are ambiguous"),
            "duplicate physical product slot override"
        );
        assert_eq!(
            vm.compose_product_layout_with_physical_type_overrides(&logical_layout, [(2, float)])
                .expect_err("out-of-range logical indexes have no component"),
            "physical product slot override has no logical component"
        );
    }
}

#[cfg(test)]
mod registered_data_named_construction_tests {
    use super::*;
    use crate::data::RuntimeDataComponent;
    use crate::modules::semantic_lowering::{DataComponentLoweringSpec, DataDeclarationLoweringSpec};
    use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr};
    use telos_semantic::identity::{DataComponentId, DeclarationId};

    fn registered_pair() -> (VM, DeclarationId, Box<[RuntimeDataComponent]>) {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("named_data_construction", "<test>");
        let owner = DeclarationId::new(vm.heap.module(module).id.clone(), "Pair".into());
        let layout = ProductLayoutSpec::new(vec![
            ProductComponentSpec {
                logical_index: 0,
                repr: ProductSlotRepr::Value,
            },
            ProductComponentSpec {
                logical_index: 1,
                repr: ProductSlotRepr::Value,
            },
        ]);
        let component_specs = vec![
            DataComponentLoweringSpec {
                id: DataComponentId::new(owner.clone(), 0),
                local_name: "left".into(),
                logical_index: 0,
            },
            DataComponentLoweringSpec {
                id: DataComponentId::new(owner.clone(), 1),
                local_name: "right".into(),
                logical_index: 1,
            },
        ]
        .into_boxed_slice();
        vm.register_data_from_spec(&DataDeclarationLoweringSpec {
            owner: owner.clone(),
            layout: Some(layout),
            components: component_specs,
        })
        .expect("source data declaration registers");
        let components = vm
            .data_registry
            .declaration(&owner)
            .expect("source data declaration schema is retained")
            .components
            .clone();
        (vm, owner, components)
    }

    #[test]
    fn registered_data_named_construction_maps_by_component_name() {
        let (mut vm, owner, _) = registered_pair();
        let value = vm
            .construct_registered_data_named(&owner, [("right", Value::int(22)), ("left", Value::int(11))])
            .expect("named components construct the registered data value");

        assert_eq!(vm.get_data_component(value, 0).expect("read left component"), Value::int(11));
        assert_eq!(vm.get_data_component(value, 1).expect("read right component"), Value::int(22));
    }

    #[test]
    fn registered_data_named_construction_rejects_unknown_component() {
        let (mut vm, owner, _) = registered_pair();
        let error = vm
            .construct_registered_data_named(&owner, [("left", Value::int(11)), ("other", Value::int(22))])
            .expect_err("unknown components must be rejected");
        assert!(error.to_string().contains("unknown data component"));
    }

    #[test]
    fn registered_data_named_construction_rejects_duplicate_component() {
        let (mut vm, owner, _) = registered_pair();
        let error = vm
            .construct_registered_data_named(&owner, [("left", Value::int(11)), ("left", Value::int(22))])
            .expect_err("duplicate components must be rejected");
        assert!(error.to_string().contains("duplicate data component"));
    }

    #[test]
    fn registered_data_named_construction_rejects_missing_component() {
        let (mut vm, owner, _) = registered_pair();
        let error = vm
            .construct_registered_data_named(&owner, [("left", Value::int(11))])
            .expect_err("missing components must be rejected");
        assert!(error.to_string().contains("missing data component"));
    }

    #[test]
    fn data_declaration_reregistration_rejects_schema_drift() {
        let (mut vm, owner, mut components) = registered_pair();
        components[0].local_name = "renamed".into();
        let descriptor = vm
            .data_registry
            .declaration(&owner)
            .and_then(|declaration| declaration.fixed_descriptor)
            .expect("fixed test declaration has a descriptor");
        let class = vm
            .data_registry
            .behavior_class_for_declaration(&owner)
            .expect("test declaration has a behavior class");

        let error = vm
            .data_registry
            .register_declaration(owner, class, components, Some(descriptor))
            .expect_err("changed component names must be rejected");
        assert!(error.contains("component schema changed"));
    }
}
