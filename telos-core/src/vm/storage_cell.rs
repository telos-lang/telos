//! Native raw access for VM-issued `StorageCell<P>` capabilities.

use crate::error::RuntimeError;
use crate::frame::FrameToken;
use crate::heap::{CellAccess, NativeStorageCell, Object, StorageCellObject, StorageLocator};
use crate::typing::RuntimeTypeRef;
use crate::value::Value;
use crate::vm::VM;
use telos_semantic::attribute_analysis::AttributeStorageId;
use telos_semantic::identity::{DispatchSide, FieldId};

fn rejected(reason: &str) -> RuntimeError {
    RuntimeError::NotAllowed(format!("StorageCell capability rejected: {reason}"))
}

impl VM {
    /// Mints an opaque cell for an already-selected physical storage location.
    ///
    /// This is crate-private VM plumbing; source code has no constructor. The
    /// caller supplies the live callback activation token and compiler-selected
    /// storage identity, exact physical type, and locator.
    pub(crate) fn mint_storage_cell(
        &mut self,
        activation: FrameToken,
        storage: AttributeStorageId,
        representation: Value,
        exact_physical: RuntimeTypeRef,
        locator: StorageLocator,
        access: CellAccess,
    ) -> Result<Value, RuntimeError> {
        let is_live_or_pending_callback_frame = self.frame_token_is_live(activation)
            || (activation.frame_index == self.frames.len() && activation.generation == self.next_frame_generation);
        if !is_live_or_pending_callback_frame {
            return Err(rejected("owning activation is no longer live"));
        }
        if representation
            .as_obj()
            .is_some_and(|object| self.heap.try_get(object).is_none())
        {
            return Err(rejected("representation value contains a stale object handle"));
        }
        self.validate_storage_locator(&storage, &locator)?;
        if matches!(&locator, StorageLocator::DataComponent { .. }) && access != CellAccess::LoadOnly {
            return Err(rejected("data component cells are read-only"));
        }
        let class = self.attribute_frame_class(telos_native_meta::UniverseKey::StorageCell)?;
        let payload = NativeStorageCell {
            activation,
            storage,
            representation,
            locator,
            exact_physical,
            access,
            revoked: false,
        };
        let root_depth = self.stack.len();
        self.stack.push(representation);
        self.stack.push(Value::obj(Self::locator_owner(&payload.locator)));
        let cell = self.heap.alloc(Object::StorageCell(Box::new(StorageCellObject { class, payload })));
        self.stack.truncate(root_depth);
        Ok(Value::obj(cell))
    }

    pub(crate) fn revoke_storage_cell(&mut self, cell: crate::heap::ObjRef) {
        if self.heap.try_get(cell).is_some()
            && let Object::StorageCell(cell_obj) = self.heap.get_mut(cell)
        {
            cell_obj.payload.revoked = true;
        }
    }

    /// Implements `StorageCell.load` without entering logical field/component dispatch.
    pub(crate) fn storage_cell_load(&mut self, cell: Value) -> Result<Value, RuntimeError> {
        let root_depth = self.stack.len();
        self.stack.push(cell);
        let result = (|| {
            let payload = self.native_storage_cell_payload(cell)?;
            self.validate_storage_cell(&payload)?;
            let value = self.load_physical_storage(&payload.locator)?;
            self.stack.push(value);
            let has_exact_type = self.value_has_exact_type(value, payload.exact_physical);
            self.stack.truncate(root_depth + 1);
            if !has_exact_type {
                return Err(rejected("physical load did not produce the exact P type"));
            }
            Ok(value)
        })();
        self.stack.truncate(root_depth);
        result
    }

    /// Implements `StorageCell.store(_)` with exact-P checking and a raw write.
    pub(crate) fn storage_cell_store(&mut self, cell: Value, value: Value) -> Result<Value, RuntimeError> {
        let root_depth = self.stack.len();
        self.stack.extend([cell, value]);
        let result = (|| {
            let payload = self.native_storage_cell_payload(cell)?;
            self.validate_storage_cell(&payload)?;
            if payload.access != CellAccess::LoadStore {
                return Err(rejected("cell was issued for load-only access"));
            }
            if !self.value_has_exact_type(value, payload.exact_physical) {
                return Err(rejected("store value does not have the exact P type"));
            }
            self.store_physical_storage(&payload.locator, value)?;
            Ok(Value::unit())
        })();
        self.stack.truncate(root_depth);
        result
    }

    fn native_storage_cell_payload(&self, cell: Value) -> Result<NativeStorageCell, RuntimeError> {
        let Some(object) = cell.as_obj().and_then(|object| self.heap.try_get(object)) else {
            return Err(RuntimeError::Type {
                expected: "StorageCell",
                found: cell.type_name(),
            });
        };
        match object {
            Object::StorageCell(cell) => Ok(cell.payload.clone()),
            _ => Err(RuntimeError::Type {
                expected: "StorageCell",
                found: cell.type_name(),
            }),
        }
    }

    fn validate_storage_cell(&self, cell: &NativeStorageCell) -> Result<(), RuntimeError> {
        if cell.revoked || !self.frame_token_is_live(cell.activation) {
            return Err(rejected("owning activation is no longer live"));
        }
        if cell
            .representation
            .as_obj()
            .is_some_and(|object| self.heap.try_get(object).is_none())
        {
            return Err(rejected("representation value contains a stale object handle"));
        }
        if matches!(&cell.locator, StorageLocator::DataComponent { .. }) && cell.access != CellAccess::LoadOnly {
            return Err(rejected("data component cells are read-only"));
        }
        self.validate_storage_locator(&cell.storage, &cell.locator)
    }

    fn validate_storage_locator(&self, storage: &AttributeStorageId, locator: &StorageLocator) -> Result<(), RuntimeError> {
        match (storage, locator) {
            (AttributeStorageId::Field(field), StorageLocator::InstanceField { owner, slot }) if field.side == DispatchSide::Instance => {
                let (declaring_class, expected_slot) = self.declared_field_layout(field)?;
                let field_symbol = self
                    .interner
                    .find(&field.name)
                    .ok_or_else(|| rejected("canonical FieldId name is not interned"))?;
                if expected_slot != *slot {
                    return Err(rejected("instance field slot does not match its canonical FieldId layout"));
                }
                match self.heap.try_get(*owner) {
                    Some(Object::Instance(instance))
                        if usize::from(*slot) < instance.slots.len()
                            && self.heap.class(instance.class).field_slots.get(&field_symbol) == Some(slot)
                            && self.class_is_or_inherits(instance.class, declaring_class) =>
                    {
                        Ok(())
                    }
                    _ => Err(rejected("instance field locator is stale or out of bounds")),
                }
            }
            (AttributeStorageId::Field(field), StorageLocator::StaticField { class, slot }) if field.side == DispatchSide::Class => {
                let (declaring_class, expected_slot) = self.declared_field_layout(field)?;
                if expected_slot != *slot {
                    return Err(rejected("static field slot does not match its canonical FieldId layout"));
                }
                match self.heap.try_get(*class) {
                    Some(Object::Class(class_object))
                        if usize::from(*slot) < class_object.static_slots.len()
                            && self.class_is_or_inherits(*class, declaring_class) =>
                    {
                        Ok(())
                    }
                    _ => Err(rejected("static field locator is stale or out of bounds")),
                }
            }
            (
                AttributeStorageId::DataComponent(storage_component),
                StorageLocator::DataComponent {
                    owner,
                    component,
                    layout,
                    physical_slot,
                },
            ) if storage_component == component => {
                let Some(Object::Data(data)) = self.heap.try_get(*owner) else {
                    return Err(rejected("data component owner is stale or has the wrong kind"));
                };
                let Some(descriptor) = self.data_registry.descriptor(data.descriptor) else {
                    return Err(rejected("data component descriptor is unavailable"));
                };
                let expected_slot = descriptor
                    .component_slots
                    .as_ref()
                    .and_then(|slots| slots.get(component.index as usize).copied())
                    .unwrap_or(component.index);
                let Some(product_layout) = self.heap.product_layouts.get(*layout) else {
                    return Err(rejected("data component layout is unavailable"));
                };
                if descriptor.semantic_owner != component.owner
                    || descriptor.layout != *layout
                    || data.storage.layout_id() != *layout
                    || expected_slot != *physical_slot
                    || product_layout.component(*physical_slot).is_none()
                {
                    return Err(rejected("data component locator disagrees with its descriptor"));
                }
                Ok(())
            }
            _ => Err(rejected("storage identity and physical locator disagree")),
        }
    }

    fn load_physical_storage(&self, locator: &StorageLocator) -> Result<Value, RuntimeError> {
        match locator {
            StorageLocator::InstanceField { owner, slot } => match self.heap.try_get(*owner) {
                Some(Object::Instance(instance)) => instance
                    .slots
                    .get(usize::from(*slot))
                    .copied()
                    .ok_or_else(|| rejected("instance field slot is out of bounds")),
                _ => Err(rejected("instance field owner is stale or has the wrong kind")),
            },
            StorageLocator::StaticField { class, slot } => match self.heap.try_get(*class) {
                Some(Object::Class(class)) => class
                    .static_slots
                    .get(usize::from(*slot))
                    .copied()
                    .ok_or_else(|| rejected("static field slot is out of bounds")),
                _ => Err(rejected("static field owner is stale or has the wrong kind")),
            },
            StorageLocator::DataComponent {
                owner,
                layout,
                physical_slot,
                ..
            } => match self.heap.try_get(*owner) {
                Some(Object::Data(data)) => {
                    let layout = self
                        .heap
                        .product_layouts
                        .get(*layout)
                        .ok_or_else(|| rejected("data component layout is unavailable"))?;
                    data.storage
                        .load_component(layout, *physical_slot)
                        .map_err(|_| rejected("data component raw load failed"))
                }
                _ => Err(rejected("data component owner is stale or has the wrong kind")),
            },
        }
    }

    fn store_physical_storage(&mut self, locator: &StorageLocator, value: Value) -> Result<(), RuntimeError> {
        match locator {
            StorageLocator::InstanceField { owner, slot } => {
                if matches!(self.heap.try_get(*owner), Some(Object::Instance(_))) {
                    let Some(slot) = self.heap.instance_mut(*owner).slots.get_mut(usize::from(*slot)) else {
                        return Err(rejected("instance field slot is out of bounds"));
                    };
                    *slot = value;
                    Ok(())
                } else {
                    Err(rejected("instance field owner is stale or has the wrong kind"))
                }
            }
            StorageLocator::StaticField { class, slot } => {
                if matches!(self.heap.try_get(*class), Some(Object::Class(_))) {
                    let Some(slot) = self.heap.class_mut(*class).static_slots.get_mut(usize::from(*slot)) else {
                        return Err(rejected("static field slot is out of bounds"));
                    };
                    *slot = value;
                    Ok(())
                } else {
                    Err(rejected("static field owner is stale or has the wrong kind"))
                }
            }
            StorageLocator::DataComponent {
                owner,
                layout,
                physical_slot,
                ..
            } => {
                let product_layout = self
                    .heap
                    .product_layouts
                    .get(*layout)
                    .cloned()
                    .ok_or_else(|| rejected("data component layout is unavailable"))?;
                if matches!(self.heap.try_get(*owner), Some(Object::Data(_))) {
                    match self.heap.get_mut(*owner) {
                        Object::Data(data) => data
                            .storage
                            .store_component(&product_layout, *physical_slot, value)
                            .map_err(|_| rejected("data component raw store failed")),
                        _ => unreachable!("data owner validated before raw store"),
                    }
                } else {
                    Err(rejected("data component owner is stale or has the wrong kind"))
                }
            }
        }
    }

    pub(crate) fn value_has_exact_type(&mut self, value: Value, expected: RuntimeTypeRef) -> bool {
        let actual = crate::typing::reify::runtime_type_of_value(self, value);
        crate::typing::inspect::equivalent(&self.runtime_typing_context, &self.typing_registry, actual, expected)
    }

    fn locator_owner(locator: &StorageLocator) -> crate::heap::ObjRef {
        match locator {
            StorageLocator::InstanceField { owner, .. } | StorageLocator::DataComponent { owner, .. } => *owner,
            StorageLocator::StaticField { class, .. } => *class,
        }
    }

    fn declared_field_layout(&self, field: &FieldId) -> Result<(crate::heap::ClassId, u16), RuntimeError> {
        let declaring_class = if let Some(stable_decl) = self
            .typing_registry
            .declaration_identity(&field.owner.module, field.owner.name.as_ref())
        {
            self.typing_registry
                .resolve_nominal(stable_decl)
                .ok_or_else(|| rejected("canonical FieldId owner has no runtime class binding"))?
        } else if let Some(module_obj) = self.module_registry.get(&field.owner.module).map(|record| record.object)
            && let Some(class_name) = self.interner.find(field.owner.name.as_ref())
            && let Some(class_id) = self
                .classes
                .get(&crate::vm::ClassKey {
                    module: module_obj,
                    name: class_name,
                })
                .copied()
        {
            class_id
        } else if !matches!(field.owner.module.project, telos_semantic::identity::ProjectIdentity::Resolved(_)) {
            let declaration = telos_semantic::metadata::stable_identity::to_stable_declaration(&field.owner);
            self.typing_registry
                .resolve_nominal(&declaration)
                .ok_or_else(|| rejected("canonical FieldId owner has no runtime class binding"))?
        } else {
            return Err(rejected("canonical FieldId owner has no runtime class binding"));
        };
        let symbol = self
            .interner
            .find(&field.name)
            .ok_or_else(|| rejected("canonical FieldId name is not interned"))?;
        let layout_class = match field.side {
            DispatchSide::Instance => declaring_class,
            DispatchSide::Class => self.heap.class(declaring_class).class,
        };
        let slot = self
            .heap
            .class(layout_class)
            .field_slots
            .get(&symbol)
            .copied()
            .ok_or_else(|| rejected("canonical FieldId is absent from its declaring class layout"))?;
        Ok((declaring_class, slot))
    }

    fn class_is_or_inherits(&self, mut class: crate::heap::ClassId, declaring: crate::heap::ClassId) -> bool {
        loop {
            if class == declaring {
                return true;
            }
            let Some(superclass) = self.heap.class(class).superclass else {
                return false;
            };
            class = superclass;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::callable::Callable;
    use crate::frame::CallContext;
    use crate::heap::{ClosureObject, InstanceObject, ObjRef};
    use crate::parameters::ParameterShape;
    use crate::product::{ProductComponentSpec, ProductLayoutSpec, ProductSlotRepr, ProductStorage};
    use std::rc::Rc;
    use telos_semantic::identity::{DataComponentId, DeclarationId};

    fn push_test_frame(vm: &mut VM, module: ObjRef) -> FrameToken {
        let callable = Rc::new(Callable {
            chunk: crate::chunk::Chunk::new(),
            max_slots: 1,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: ParameterShape::closure(0, false),
            name_sym: vm.interner.intern("storage_cell_test_frame"),
            local_names: Vec::new(),
        });
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
        })));
        let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        let activation = frame.token(vm.frames.len());
        vm.frames.push(frame);
        activation
    }

    #[test]
    fn storage_cell_checks_exact_p_liveness_and_traces_roots() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("storage_cell_test", "storage_cell_test");
        let object_class = vm.resolve_builtin_class_name("Object").expect("Object class");
        let owner_class = vm.create_class(module, "StorageCellOwner", Some(object_class));
        vm.heap.class_mut(owner_class).field_count = 1;
        let owner = vm.heap.alloc(Object::Instance(InstanceObject::new(owner_class, 1)));
        let representation_object = vm.heap.alloc_string("storage_cell_representation".into());
        vm.heap.instance_mut(owner).slots[0] = Value::int(17);
        let declaration = DeclarationId::new(vm.heap.module(module).id.clone(), "StorageCellOwner".into());
        let field_name = vm.interner.intern("value");
        vm.heap.class_mut(owner_class).field_slots.insert(field_name, 0);
        vm.typing_registry.register_nominal_binding(
            telos_semantic::metadata::stable_identity::to_stable_declaration(&declaration),
            owner_class,
        );

        let activation = push_test_frame(&mut vm, module);

        let exact_physical = crate::typing::reify::runtime_type_of_value(&mut vm, Value::int(17));
        let payload = NativeStorageCell {
            activation,
            storage: AttributeStorageId::Field(FieldId::new(declaration, "value", DispatchSide::Instance)),
            representation: Value::obj(representation_object),
            locator: StorageLocator::InstanceField { owner, slot: 0 },
            exact_physical,
            access: CellAccess::LoadStore,
            revoked: false,
        };
        let native = StorageCellObject { class: owner_class, payload };
        let cell = Value::obj(vm.heap.alloc(Object::StorageCell(Box::new(native))));
        assert_eq!(vm.storage_cell_load(cell).unwrap(), Value::int(17));
        assert!(matches!(vm.storage_cell_store(cell, Value::bool(true)), Err(RuntimeError::NotAllowed(_))));
        assert_eq!(vm.heap.instance(owner).slots[0], Value::int(17));
        assert_eq!(vm.storage_cell_store(cell, Value::int(21)).unwrap(), Value::unit());
        assert_eq!(vm.storage_cell_load(cell).unwrap(), Value::int(21));

        let stale_activation = activation;
        vm.frames.clear();
        let replacement_activation = push_test_frame(&mut vm, module);
        assert_eq!(replacement_activation.frame_index, stale_activation.frame_index, "frame slot is reused");
        assert_ne!(replacement_activation.generation, stale_activation.generation, "reused slot gets a new generation");
        assert!(!vm.frame_token_is_live(stale_activation));
        assert!(vm.frame_token_is_live(replacement_activation));
        assert!(matches!(vm.storage_cell_load(cell), Err(RuntimeError::NotAllowed(_))));
        assert!(matches!(vm.storage_cell_store(cell, Value::int(34)), Err(RuntimeError::NotAllowed(_))));
        assert_eq!(vm.heap.instance(owner).slots[0], Value::int(21));

        let cell_handle = cell.as_obj().expect("cell is a heap object");
        let root_depth = vm.stack.len();
        vm.stack.push(cell);
        vm.force_gc();
        assert!(vm.heap.try_get(cell_handle).is_some(), "the explicit cell root keeps the cell alive");
        assert!(vm.heap.try_get(owner).is_some(), "the live cell traces its physical storage owner");
        assert!(vm.heap.try_get(representation_object).is_some(), "the live cell traces its representation object");

        vm.stack.truncate(root_depth);
        vm.force_gc();
        assert!(vm.heap.try_get(cell_handle).is_none(), "the cell is collectible after dropping its root");
        assert!(vm.heap.try_get(owner).is_none(), "the owner is collectible after the cell is swept");
        assert!(vm.heap.try_get(representation_object).is_none(), "the representation is collectible after the cell is swept");
    }

    #[test]
    fn data_component_cells_validate_identity_and_are_load_only() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("storage_cell_data_test", "storage_cell_data_test");
        let behavior_class = vm.resolve_builtin_class_name("Object").expect("Object class");
        let declaration = DeclarationId::new(vm.heap.module(module).id.clone(), "StorageCellData".into());
        let component = DataComponentId::new(declaration.clone(), 0);
        let storage_identity = AttributeStorageId::DataComponent(component.clone());
        let layout = ProductLayoutSpec::new(vec![
            ProductComponentSpec {
                logical_index: 0,
                repr: ProductSlotRepr::Int64,
            },
            ProductComponentSpec {
                logical_index: 1,
                repr: ProductSlotRepr::Int64,
            },
        ])
        .build_layout()
        .expect("valid product layout");
        let layout_id = vm.heap.product_layouts.register(layout.clone());
        let descriptor = vm.data_registry.register_with_component_slots(
            declaration.clone(),
            behavior_class,
            None,
            layout_id,
            Some(vec![1].into_boxed_slice()),
        );
        let data_storage = ProductStorage::from_values(layout_id, &layout, &[Value::int(5), Value::int(17)])
            .expect("data storage matches the product layout");
        let owner = vm.heap.alloc_data(descriptor, data_storage);
        let activation = push_test_frame(&mut vm, module);
        let locator = StorageLocator::DataComponent {
            owner,
            component: component.clone(),
            layout: layout_id,
            physical_slot: 1,
        };

        assert!(vm.validate_storage_locator(&storage_identity, &locator).is_ok());

        let mismatched_component = StorageLocator::DataComponent {
            owner,
            component: DataComponentId::new(declaration, 1),
            layout: layout_id,
            physical_slot: 1,
        };
        assert!(matches!(
            vm.validate_storage_locator(&storage_identity, &mismatched_component),
            Err(RuntimeError::NotAllowed(_))
        ));

        let mismatched_slot = StorageLocator::DataComponent {
            owner,
            component: component.clone(),
            layout: layout_id,
            physical_slot: 0,
        };
        assert!(matches!(
            vm.validate_storage_locator(&storage_identity, &mismatched_slot),
            Err(RuntimeError::NotAllowed(_))
        ));

        let exact_physical = crate::typing::reify::runtime_type_of_value(&mut vm, Value::int(17));
        assert!(matches!(
            vm.mint_storage_cell(
                activation,
                storage_identity.clone(),
                Value::obj(behavior_class),
                exact_physical,
                locator.clone(),
                CellAccess::LoadStore,
            ),
            Err(RuntimeError::NotAllowed(_))
        ));

        let payload = NativeStorageCell {
            activation,
            storage: storage_identity,
            representation: Value::obj(behavior_class),
            locator: locator.clone(),
            exact_physical,
            access: CellAccess::LoadOnly,
            revoked: false,
        };
        let cell = Value::obj(vm.heap.alloc(Object::StorageCell(Box::new(StorageCellObject {
            class: behavior_class,
            payload,
        }))));

        assert_eq!(vm.storage_cell_load(cell).unwrap(), Value::int(17));
        assert!(matches!(vm.storage_cell_store(cell, Value::int(29)), Err(RuntimeError::NotAllowed(_))));
        let product_layout = vm.heap.product_layouts.get(layout_id).expect("registered product layout");
        assert_eq!(
            vm.heap.data(owner).storage.load_component(product_layout, 1).unwrap(),
            Value::int(17)
        );

        let bool_physical = crate::typing::reify::runtime_type_of_value(&mut vm, Value::bool(true));
        let mismatched_type_cell = Value::obj(vm.heap.alloc(Object::StorageCell(Box::new(StorageCellObject {
            class: behavior_class,
            payload: NativeStorageCell {
                activation,
                storage: AttributeStorageId::DataComponent(component),
                representation: Value::obj(behavior_class),
                locator,
                exact_physical: bool_physical,
                access: CellAccess::LoadOnly,
                revoked: false,
            },
        }))));
        assert!(matches!(vm.storage_cell_load(mismatched_type_cell), Err(RuntimeError::NotAllowed(_))));
    }

    #[test]
    fn static_field_cells_load_store_and_reject_wrong_class_or_slot() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("storage_cell_static_test", "storage_cell_static_test");
        let object_class = vm.resolve_builtin_class_name("Object").expect("Object class");
        let owner_class = vm.create_class(module, "StorageCellStaticOwner", Some(object_class));
        let unrelated_class = vm.create_class(module, "StorageCellUnrelated", Some(object_class));
        let declaration = DeclarationId::new(vm.heap.module(module).id.clone(), "StorageCellStaticOwner".into());
        let field_name = vm.interner.intern("sharedValue");
        let metaclass = vm.heap.class(owner_class).class;
        vm.heap.class_mut(metaclass).field_slots.insert(field_name, 0);
        vm.heap.class_mut(owner_class).static_slots = vec![Value::int(17), Value::int(29)].into_boxed_slice();
        vm.heap.class_mut(unrelated_class).static_slots = vec![Value::int(41)].into_boxed_slice();
        vm.typing_registry.register_nominal_binding(
            telos_semantic::metadata::stable_identity::to_stable_declaration(&declaration),
            owner_class,
        );

        let activation = push_test_frame(&mut vm, module);
        let storage = AttributeStorageId::Field(FieldId::new(declaration, "sharedValue", DispatchSide::Class));
        let exact_physical = crate::typing::reify::runtime_type_of_value(&mut vm, Value::int(17));
        // Construct this internal capability directly to exercise raw locator mechanics only.
        let make_cell = |vm: &mut VM, locator: StorageLocator| {
            let payload = NativeStorageCell {
                activation,
                storage: storage.clone(),
                representation: Value::obj(object_class),
                locator,
                exact_physical,
                access: CellAccess::LoadStore,
                revoked: false,
            };
            Value::obj(vm.heap.alloc(Object::StorageCell(Box::new(StorageCellObject {
                class: owner_class,
                payload,
            }))))
        };

        let cell = make_cell(
            &mut vm,
            StorageLocator::StaticField {
                class: owner_class,
                slot: 0,
            },
        );
        assert_eq!(vm.storage_cell_load(cell).unwrap(), Value::int(17));
        assert_eq!(vm.storage_cell_store(cell, Value::int(23)).unwrap(), Value::unit());
        assert_eq!(vm.storage_cell_load(cell).unwrap(), Value::int(23));

        assert_eq!(vm.heap.class(owner_class).static_slots.len(), 2, "wrong slot is in bounds");
        let wrong_slot = make_cell(
            &mut vm,
            StorageLocator::StaticField {
                class: owner_class,
                slot: 1,
            },
        );
        assert!(matches!(vm.storage_cell_load(wrong_slot), Err(RuntimeError::NotAllowed(_))));
        assert!(matches!(vm.storage_cell_store(wrong_slot, Value::int(31)), Err(RuntimeError::NotAllowed(_))));
        assert_eq!(vm.heap.class(owner_class).static_slots[0], Value::int(23));
        assert_eq!(vm.heap.class(owner_class).static_slots[1], Value::int(29));

        assert_eq!(vm.heap.class(unrelated_class).static_slots.len(), 1, "wrong class slot is in bounds");
        let wrong_class = make_cell(
            &mut vm,
            StorageLocator::StaticField {
                class: unrelated_class,
                slot: 0,
            },
        );
        assert!(matches!(vm.storage_cell_load(wrong_class), Err(RuntimeError::NotAllowed(_))));
        assert!(matches!(vm.storage_cell_store(wrong_class, Value::int(43)), Err(RuntimeError::NotAllowed(_))));
        assert_eq!(vm.heap.class(unrelated_class).static_slots[0], Value::int(41));
    }
}
