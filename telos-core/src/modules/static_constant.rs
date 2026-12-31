//! Runtime materialization of canonical checked static-constant descriptors.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{ArrayObject, ObjRef, Object, VectorObject};
use crate::modules::linkage::RuntimeStaticConstantRef;
use crate::modules::semantic_lowering::{StaticConstantLoweringSpec, StaticConstantRuntimeDescriptor};
use crate::value::Value;
use crate::vm::VM;
use std::collections::HashMap;
use telos_semantic::materialization::{MaterializationDescriptor, SequenceMaterializationKind};
use telos_semantic::static_eval::StaticAllocationId;
use telos_semantic::static_value::StaticInt;

impl VM {
    pub(crate) fn static_constant_spec(&self, module: &telos_modules::ModuleId, name: &str) -> Option<StaticConstantLoweringSpec> {
        self.module_registry
            .get(module)
            .and_then(|record| self.heap.module(record.object).lowering.as_ref())
            .and_then(|lowering| lowering.static_constants.get(name))
            .cloned()
    }

    fn materialize_static_constant_value(&mut self, spec: &StaticConstantLoweringSpec) -> PhResult<Value> {
        match spec.runtime_descriptor.as_deref() {
            Some(descriptor) => self.materialize_runtime_descriptor(descriptor, &spec.id),
            None => self.materialize_descriptor(&spec.descriptor, &spec.id),
        }
    }

    pub(crate) fn materialize_runtime_descriptor(&mut self, descriptor: &StaticConstantRuntimeDescriptor, owner: &dyn std::fmt::Display) -> PhResult<Value> {
        // A compound constant may fail after constructing a nested capability.
        // Keep new allocations rooted by the descriptor walk and publish them
        // together only when the entire value has been constructed.
        let depth = self.temp_root_depth();
        let mut pending = HashMap::new();
        let result = self.materialize_descriptor_in_transaction(descriptor, owner, &mut pending);
        self.truncate_temp_roots(depth);
        let value = result?;
        // Represented data construction can re-enter the VM. Never replace an
        // identity that another successful materialization published meanwhile.
        if pending
            .iter()
            .any(|(id, (module, _))| self.heap.module(*module).static_family_allocations.contains_key(*id))
        {
            return Err(RuntimeError::NotAllowed("reentrant static Family allocation".into()).into());
        }
        for (id, (module, family)) in pending {
            self.heap.module_mut(module).static_family_allocations.insert(id.clone(), family);
        }
        self.push_temp_root(value);
        Ok(value)
    }

    fn materialize_descriptor_in_transaction<'a>(
        &mut self,
        descriptor: &'a StaticConstantRuntimeDescriptor,
        owner: &dyn std::fmt::Display,
        pending: &mut HashMap<&'a StaticAllocationId, (ObjRef, Value)>,
    ) -> PhResult<Value> {
        use StaticConstantRuntimeDescriptor as D;

        let value = match descriptor {
            D::Materialized(descriptor) => return self.materialize_descriptor(descriptor, owner),
            D::Sequence { kind, elements } => {
                let mut values = Vec::new();
                values.try_reserve_exact(elements.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                for element in elements.iter() {
                    values.push(self.materialize_descriptor_in_transaction(element, owner, pending)?);
                }
                let object = match kind {
                    SequenceMaterializationKind::Vector => Object::Vector(VectorObject::new(values.into_boxed_slice())),
                    SequenceMaterializationKind::FrozenArray => Object::Array(ArrayObject::from_vec_frozen(values)),
                };
                Value::obj(self.heap.alloc(object))
            }
            D::Tuple(elements) => {
                let mut values = Vec::with_capacity(elements.len());
                for element in elements.iter() {
                    values.push(self.materialize_descriptor_in_transaction(element, owner, pending)?);
                }
                crate::product::finish_tuple(self, values, Vec::new()).map_err(|error| RuntimeError::Internal(format!("{error:?}")))?
            }
            D::LabeledTuple { positionals, labeled } => {
                let mut pos = Vec::with_capacity(positionals.len());
                for element in positionals.iter() {
                    pos.push(self.materialize_descriptor_in_transaction(element, owner, pending)?);
                }
                let mut lab = Vec::with_capacity(labeled.len());
                for (label, element) in labeled.iter() {
                    let symbol = self.interner.intern(label);
                    lab.push((symbol, self.materialize_descriptor_in_transaction(element, owner, pending)?));
                }
                crate::product::finish_tuple(self, pos, lab).map_err(|error| RuntimeError::Internal(format!("{error:?}")))?
            }
            D::Record(fields) => {
                let mut values = Vec::with_capacity(fields.len());
                for (key, field) in fields.iter() {
                    values.push((key.clone(), self.materialize_descriptor_in_transaction(field, owner, pending)?));
                }
                crate::product::finish_record(self, values).map_err(|error| RuntimeError::Internal(format!("{error:?}")))?
            }
            D::Pack { positionals, labeled } => {
                let mut positional_values = Vec::with_capacity(positionals.len());
                for element in positionals.iter() {
                    positional_values.push(self.materialize_descriptor_in_transaction(element, owner, pending)?);
                }
                let mut labeled_values = Vec::with_capacity(labeled.len());
                for (name, element) in labeled.iter() {
                    let symbol = self.interner.intern(name);
                    labeled_values.push((symbol, self.materialize_descriptor_in_transaction(element, owner, pending)?));
                }
                crate::product::finish_pack(self, positional_values, labeled_values).map_err(|error| RuntimeError::Internal(format!("{error:?}")))?
            }
            D::Variant { variant, payload } => {
                let runtime_variant = self
                    .adt_registry
                    .variant_by_semantic(variant)
                    .ok_or_else(|| RuntimeError::Internal(format!("static constant {owner} names unregistered variant {variant:?}")))?;
                let mut fields = Vec::new();
                fields.try_reserve_exact(payload.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                for field in payload.iter() {
                    fields.push(self.materialize_descriptor_in_transaction(field, owner, pending)?);
                }
                self.construct_variant_value(runtime_variant, fields)?
            }
            D::Data { construction, components } => {
                let mut arguments = Vec::new();
                arguments.try_reserve_exact(components.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                for component in components.iter() {
                    arguments.push(self.materialize_descriptor_in_transaction(component, owner, pending)?);
                }
                self.drive_construct_data_from_spec(construction, arguments).map_err(|error| match error {
                    crate::error::VmDriveError::Guest(err) => err,
                    _ => RuntimeError::NotAllowed("represented static data construction suspended unexpectedly".into()).into(),
                })?
            }
            D::BoundFamily {
                allocation,
                receiver,
                callable,
            } => {
                let module = self
                    .module_registry
                    .get(&allocation.root.owner_module)
                    .ok_or_else(|| RuntimeError::Internal(format!("static Family {owner} has no allocation owner module")))?
                    .object;
                if let Some(value) = self
                    .heap
                    .module(module)
                    .static_family_allocations
                    .get(allocation)
                    .copied()
                    .or_else(|| pending.get(allocation).map(|(_, value)| *value))
                {
                    value
                } else {
                    let receiver = self.materialize_descriptor_in_transaction(receiver, owner, pending)?;
                    let class = self.resolve_declaration_class(
                        callable
                            .try_declaration_owner()
                            .ok_or_else(|| RuntimeError::Internal("static Family has no nominal owner".into()))?,
                    )?;
                    if receiver.class(self) != class {
                        return Err(RuntimeError::NotAllowed("static Family receiver does not match its admitted declaration".into()).into());
                    }
                    let selector = self.get_or_intern(&callable.selector.encode());
                    let world = self.capture_dispatch_world();
                    let Some(crate::method::FrozenMethodBinding::Direct(method)) = world.world().local_method(class, selector) else {
                        return Err(RuntimeError::NotAllowed("static Family requires a directly admitted ordinary method".into()).into());
                    };
                    let method = self.heap.method(method);
                    if method.visibility != crate::method::MemberVisibility::Public || method.signature.rest.is_some() || method.route.is_some() {
                        return Err(RuntimeError::NotAllowed("static Family requires a public ordinary exact operation".into()).into());
                    }
                    // No ambient materializer authority is retained. A public
                    // operation needs neither lexical class nor module access.
                    let value = Value::obj(self.heap.alloc(Object::Family(Box::new(crate::heap::FamilyObject {
                        restricted_scope: None,
                        receiver,
                        spec: crate::heap::FamilySpec::Exact(selector),
                        exact_authority: Some(crate::heap::ExactFamilyAuthority {
                            selector,
                            access: None,
                            origin: crate::method::RuntimeAccessOrigin::none(),
                        }),
                        pattern_authority: None,
                        conditional: std::sync::Arc::from([]),
                        trait_dispatch: None,
                    }))));
                    pending.insert(allocation, (module, value));
                    value
                }
            }
            D::LayoutSlot {
                application,
                key,
                dynamic_type,
            } => self.materialize_attribute_layout_slot(application, key, *dynamic_type)?,
            D::TypeValue { recipe, certify_test } => self.materialize_type_value_descriptor(*recipe, *certify_test)?,
        };
        self.push_temp_root(value);
        Ok(value)
    }

    fn runtime_descriptor_ready(&self, descriptor: &StaticConstantRuntimeDescriptor) -> bool {
        use StaticConstantRuntimeDescriptor as D;

        match descriptor {
            D::Materialized(descriptor) => self.descriptor_variants_registered(descriptor),
            D::Sequence { elements, .. } | D::Tuple(elements) => elements.iter().all(|element| self.runtime_descriptor_ready(element)),
            D::Record(fields) => fields.iter().all(|(_, field)| self.runtime_descriptor_ready(field)),
            D::LabeledTuple { positionals, labeled } | D::Pack { positionals, labeled } => {
                positionals.iter().all(|element| self.runtime_descriptor_ready(element))
                    && labeled.iter().all(|(_, element)| self.runtime_descriptor_ready(element))
            }
            D::Variant { variant, payload } => {
                self.adt_registry.variant_by_semantic(variant).is_some() && payload.iter().all(|field| self.runtime_descriptor_ready(field))
            }
            D::Data { construction, components, .. } => {
                self.data_registry.behavior_class_for_declaration(&construction.constructor.owner).is_some()
                    && components.iter().all(|component| self.runtime_descriptor_ready(component))
            }
            D::BoundFamily {
                allocation,
                receiver,
                callable,
            } => {
                self.module_registry.get(&allocation.root.owner_module).is_some()
                    && self.runtime_descriptor_ready(receiver)
                    && callable
                        .try_declaration_owner()
                        .and_then(|owner| self.resolve_declaration_class(owner).ok())
                        .is_some_and(|class| {
                            self.interner
                                .find(&callable.selector.encode())
                                .is_some_and(|selector| self.capture_dispatch_world().world().local_method(class, selector).is_some())
                        })
            }
            D::LayoutSlot { dynamic_type, .. } => self.attribute_layout_slot_class_ready(dynamic_type.is_some()),
            D::TypeValue { .. } => self.universe.typing_classes.get("TypeDescriptor").is_some(),
        }
    }

    pub(crate) fn materialize_type_value_descriptor(&mut self, recipe: crate::typing::RuntimeTypeRecipe, certify_test: bool) -> PhResult<Value> {
        let env = crate::typing::environment::RuntimeTypeEnvironment::new(Vec::new());
        let runtime_ty = crate::typing::environment::instantiate_reified_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("static TypeValue has no ground runtime witness".into()))?;
        let descriptor_class = self
            .universe
            .typing_classes
            .get("TypeDescriptor")
            .ok_or_else(|| RuntimeError::Internal("typing class `TypeDescriptor` is not bootstrapped".into()))?;
        let value = crate::typing::reify::reify_runtime_type_form(
            &mut self.runtime_typing_context,
            runtime_ty,
            &self.typing_registry,
            &mut self.heap,
            descriptor_class,
        )?;
        if certify_test {
            crate::typing::membership::certify_runtime_descriptor_as_test(self, value)?;
        }
        Ok(value)
    }

    pub(crate) fn materialize_descriptor(&mut self, descriptor: &MaterializationDescriptor, owner: &dyn std::fmt::Display) -> PhResult<Value> {
        let value = match descriptor {
            MaterializationDescriptor::Unit => Value::unit(),
            MaterializationDescriptor::Bool(value) => Value::bool(*value),
            MaterializationDescriptor::Char(value) => Value::char(*value),
            MaterializationDescriptor::Int(StaticInt::Small(value)) => Value::int(*value),
            MaterializationDescriptor::Int(StaticInt::Large(value)) => Value::obj(self.heap.alloc(Object::LargeInt(value.as_ref().clone()))),
            MaterializationDescriptor::Float(value) => Value::float(value.to_f64()),
            MaterializationDescriptor::Range(range) => {
                use telos_type_meta::range_value::StaticRangeBound;
                let materialize_bound = |vm: &mut VM, bound: Option<&StaticRangeBound>| -> Option<Value> {
                    let bound = bound?;
                    let value = match bound {
                        StaticRangeBound::Int(StaticInt::Small(i)) => Value::int(*i),
                        StaticRangeBound::Int(StaticInt::Large(big)) => {
                            let obj = vm.heap.alloc(Object::LargeInt(big.as_ref().clone()));
                            let val = Value::obj(obj);
                            vm.push_temp_root(val);
                            val
                        }
                        StaticRangeBound::FloatBits(bits) => Value::float(f64::from_bits(*bits)),
                    };
                    Some(value)
                };
                let depth = self.temp_root_depth();
                let lower = materialize_bound(self, range.lower());
                let upper = materialize_bound(self, range.upper());
                let obj = self
                    .heap
                    .alloc(Object::Range(crate::heap::RangeObject::new(lower, upper, range.upper_inclusive())));
                self.truncate_temp_roots(depth);
                Value::obj(obj)
            }
            MaterializationDescriptor::String(value) => {
                let mut string = String::new();
                string.try_reserve_exact(value.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                string.push_str(value);
                self.alloc_string_value(string)
            }
            MaterializationDescriptor::Symbol(value) => Value::symbol(self.interner.intern(value.as_ref())),
            MaterializationDescriptor::Sequence { kind, elements } => {
                let mut values = Vec::new();
                values.try_reserve_exact(elements.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                for element in elements.iter() {
                    values.push(self.materialize_descriptor(element, owner)?);
                }
                let object = match kind {
                    SequenceMaterializationKind::Vector => Object::Vector(VectorObject::new(values.into_boxed_slice())),
                    SequenceMaterializationKind::FrozenArray => Object::Array(ArrayObject::from_vec_frozen(values)),
                };
                Value::obj(self.heap.alloc(object))
            }
            MaterializationDescriptor::Tuple(elements) => {
                let mut values = Vec::with_capacity(elements.len());
                for element in elements.iter() {
                    values.push(self.materialize_descriptor(element, owner)?);
                }
                crate::product::finish_tuple(self, values, Vec::new()).map_err(|e| RuntimeError::Internal(format!("{e:?}")))?
            }
            MaterializationDescriptor::LabeledTuple { positionals, labeled } => {
                let mut pos = Vec::with_capacity(positionals.len());
                for element in positionals.iter() {
                    pos.push(self.materialize_descriptor(element, owner)?);
                }
                let mut lab = Vec::with_capacity(labeled.len());
                for (label, element) in labeled.iter() {
                    let symbol = self.interner.intern(label);
                    lab.push((symbol, self.materialize_descriptor(element, owner)?));
                }
                crate::product::finish_tuple(self, pos, lab).map_err(|error| RuntimeError::Internal(format!("{error:?}")))?
            }
            MaterializationDescriptor::Record(fields) => {
                let mut rec_fields = Vec::with_capacity(fields.len());
                for (key, element) in fields.iter() {
                    let val = self.materialize_descriptor(element, owner)?;
                    rec_fields.push((key.clone(), val));
                }
                crate::product::finish_record(self, rec_fields).map_err(|e| RuntimeError::Internal(format!("{e:?}")))?
            }
            MaterializationDescriptor::Pack { positionals, labeled } => {
                let mut pos = Vec::with_capacity(positionals.len());
                for element in positionals.iter() {
                    pos.push(self.materialize_descriptor(element, owner)?);
                }
                let mut lab = Vec::with_capacity(labeled.len());
                for (sym_name, element) in labeled.iter() {
                    let sym = self.interner.intern(sym_name);
                    let val = self.materialize_descriptor(element, owner)?;
                    lab.push((sym, val));
                }
                crate::product::finish_pack(self, pos, lab).map_err(|e| RuntimeError::Internal(format!("{e:?}")))?
            }
            MaterializationDescriptor::NullaryVariant(variant) => {
                let runtime_variant = self
                    .adt_registry
                    .variant_by_semantic(variant)
                    .ok_or_else(|| RuntimeError::Internal(format!("static constant {owner} names unregistered variant {variant:?}")))?;
                let descriptor = self
                    .adt_registry
                    .variant_descriptor(runtime_variant)
                    .ok_or_else(|| RuntimeError::Internal(format!("static constant {owner} names variant without descriptor")))?;
                descriptor.singleton.unwrap_or_else(|| Value::adt_singleton(runtime_variant))
            }
            MaterializationDescriptor::Variant { variant, payload } => {
                let runtime_variant = self
                    .adt_registry
                    .variant_by_semantic(variant)
                    .ok_or_else(|| RuntimeError::Internal(format!("static constant {owner} names unregistered variant {variant:?}")))?;
                let mut fields = Vec::new();
                fields.try_reserve_exact(payload.len()).map_err(|_| RuntimeError::ResourceLimit)?;
                for field in payload.iter() {
                    fields.push(self.materialize_descriptor(field, owner)?);
                }
                // `Option` constructs its immediate `Some` depth encoding here (TDR-0077).
                self.construct_variant_value(runtime_variant, fields)?
            }
            MaterializationDescriptor::DeferredStructural(_) | MaterializationDescriptor::Unsupported(_) => {
                return Err(RuntimeError::Internal(format!("static constant {owner} has no supported runtime materialization")).into());
            }
        };
        // Keep every heap child alive while the enclosing descriptor is still
        // being assembled. The caller brackets one complete owner
        // materialization with a temp-root depth and releases these roots only
        // after the canonical module cache has taken ownership.
        self.push_temp_root(value);
        Ok(value)
    }

    /// Whether every variant named by `descriptor` is registered in the runtime ADT registry.
    pub(crate) fn descriptor_variants_registered(&self, descriptor: &MaterializationDescriptor) -> bool {
        match descriptor {
            MaterializationDescriptor::NullaryVariant(variant) => self.adt_registry.variant_by_semantic(variant).is_some(),
            MaterializationDescriptor::Variant { variant, payload } => {
                self.adt_registry.variant_by_semantic(variant).is_some() && payload.iter().all(|field| self.descriptor_variants_registered(field))
            }
            MaterializationDescriptor::Sequence { elements, .. } | MaterializationDescriptor::Tuple(elements) => {
                elements.iter().all(|element| self.descriptor_variants_registered(element))
            }
            MaterializationDescriptor::Record(fields) => fields.iter().all(|(_, field)| self.descriptor_variants_registered(field)),
            MaterializationDescriptor::LabeledTuple { positionals, labeled } | MaterializationDescriptor::Pack { positionals, labeled } => {
                positionals.iter().all(|element| self.descriptor_variants_registered(element))
                    && labeled.iter().all(|(_, element)| self.descriptor_variants_registered(element))
            }
            _ => true,
        }
    }

    /// Ensures a checked constant has one materialized value in its canonical
    /// owner module and returns its VM-local source identity.
    pub(crate) fn ensure_static_constant_materialized(&mut self, spec: &StaticConstantLoweringSpec) -> PhResult<RuntimeStaticConstantRef> {
        let owner_id = spec.id.module();
        let owner = self
            .module_registry
            .get(owner_id)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("static constant {} has no registered owner module", spec.id)))?;
        let name = self.interner.intern(spec.id.name());
        if self.heap.module(owner).static_constants.contains_key(&name) {
            return Ok(RuntimeStaticConstantRef { module: owner, name });
        }

        // A variant is only addressable once its enum body has registered it, which can
        // happen after export linking; `resolve_static_constant` materializes it on first read.
        let runtime_ready = spec.runtime_descriptor.as_deref().map_or_else(
            || self.descriptor_variants_registered(&spec.descriptor),
            |descriptor| self.runtime_descriptor_ready(descriptor),
        );
        if !runtime_ready {
            return Ok(RuntimeStaticConstantRef { module: owner, name });
        }

        let root_depth = self.temp_root_depth();
        let value = match self.materialize_static_constant_value(spec) {
            Ok(value) => value,
            Err(error) => {
                self.truncate_temp_roots(root_depth);
                return Err(error);
            }
        };
        self.heap.module_mut(owner).static_constants.insert(name, value);
        self.truncate_temp_roots(root_depth);
        Ok(RuntimeStaticConstantRef { module: owner, name })
    }

    /// Resolves a canonical static-constant reference to its owner-held value.
    ///
    /// Constants are materialized lazily here on first read and cached in their
    /// canonical owner module's `static_constants` map.
    pub(crate) fn resolve_static_constant(&mut self, reference: RuntimeStaticConstantRef) -> PhResult<Value> {
        let name = self.resolve_symbol(reference.name).to_string();
        let Some(Object::Module(module)) = self.heap.try_get(reference.module) else {
            return Err(RuntimeError::Internal(format!("static constant {name} has no live owner module at {:?}", reference.module)).into());
        };
        if let Some(value) = module.static_constants.get(&reference.name).copied() {
            return Ok(value);
        }
        let module_id = module.id.clone();
        if let Some(spec) = self.static_constant_spec(&module_id, &name) {
            self.ensure_static_constant_materialized(&spec)?;
            if let Some(Object::Module(module)) = self.heap.try_get(reference.module)
                && let Some(value) = module.static_constants.get(&reference.name).copied()
            {
                return Ok(value);
            }
        }
        Err(RuntimeError::Internal(format!("static constant {module_id}::{name} is not materialized")).into())
    }

    /// Reconstructs the semantic symbol identity represented by a runtime
    /// constant reference, preserving the canonical owner across re-exports.
    pub(crate) fn runtime_static_constant_symbol(&self, reference: RuntimeStaticConstantRef) -> PhResult<telos_modules::SymbolId> {
        let name = self.resolve_symbol(reference.name);
        let Some(Object::Module(module)) = self.heap.try_get(reference.module) else {
            return Err(RuntimeError::Internal(format!("static constant {name} has no live owner module at {:?}", reference.module)).into());
        };
        Ok(telos_modules::SymbolId {
            module: module.id.clone(),
            name: name.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath};
    use telos_semantic::materialization::{DeferredStructuralKind, SequenceMaterializationKind};
    use telos_semantic::scalar::StaticInt;
    use telos_semantic::static_constant::StaticConstantId;

    #[test]
    fn static_range_native_kernel_materialization_and_gc() {
        use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
        let mut vm = VM::new_kernel();
        let lower: num_bigint::BigInt = "-184467440737095516160001".parse().unwrap();
        let upper: num_bigint::BigInt = "184467440737095516160002".parse().unwrap();
        let payload = StaticRange::try_new(
            Some(StaticRangeBound::Int(StaticInt::new(lower.clone()))),
            Some(StaticRangeBound::Int(StaticInt::new(upper.clone()))),
            true,
        )
        .unwrap();
        let depth = vm.temp_root_depth();
        let value = vm
            .materialize_descriptor(&MaterializationDescriptor::Range(payload), &"range kernel witness")
            .unwrap();
        assert_eq!(vm.temp_root_depth(), depth + 1, "descriptor retains only the returned Range root");
        let object = value.as_obj().unwrap();
        let range = *vm.heap.as_range(object).expect("native Range heap identity");
        let first = range.lower().unwrap().as_obj().unwrap();
        let last = range.upper().unwrap().as_obj().unwrap();
        assert!(range.upper_inclusive());
        vm.force_gc();
        assert_eq!(vm.heap.as_large_int(first), Some(&lower));
        assert_eq!(vm.heap.as_large_int(last), Some(&upper));
        assert_eq!(vm.heap.as_range(object), Some(&range));
        let float = StaticRange::try_new(None, Some(StaticRangeBound::FloatBits((-0.0f64).to_bits())), true).unwrap();
        let float = vm.materialize_descriptor(&MaterializationDescriptor::Range(float), &"open Range").unwrap();
        let float = vm.heap.as_range(float.as_obj().unwrap()).unwrap();
        assert_eq!(float.lower(), None);
        assert_eq!(float.upper().unwrap().as_float().unwrap().to_bits(), (-0.0f64).to_bits());
        assert!(float.upper_inclusive());
        vm.truncate_temp_roots(depth);
    }

    #[test]
    fn option_variant_constants_materialize_as_immediates() {
        // TDR-0098 §2 / TDR-0077: `Option` static values load as immediate depth encodings.
        let mut vm = VM::new();
        let owner_id = vm.module_registry.iter().next().expect("bootstrapped owner module").0.clone();
        let ids = vm.adt_registry.native_option_variants().expect("native Option variants are bound");
        let some = vm.adt_registry.variant_descriptor(ids.some).unwrap().semantic_id.clone();
        let none = vm.adt_registry.variant_descriptor(ids.none).unwrap().semantic_id.clone();

        let some_three = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_some_three"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Variant {
                variant: some.clone(),
                payload: Arc::from([MaterializationDescriptor::Int(StaticInt::Small(3))]),
            },
        };
        let reference = vm.ensure_static_constant_materialized(&some_three).expect("Some(3) materializes");
        let value = vm.resolve_static_constant(reference).unwrap();
        assert_eq!(value, Value::int(3).wrap_some().unwrap(), "Some(3) is the immediate Some encoding");

        let nested = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_some_none"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Variant {
                variant: some,
                payload: Arc::from([MaterializationDescriptor::NullaryVariant(none)]),
            },
        };
        let reference = vm.ensure_static_constant_materialized(&nested).expect("Some(None) materializes");
        assert_eq!(vm.resolve_static_constant(reference).unwrap(), Value::none().wrap_some().unwrap());
    }

    #[test]
    fn canonical_materialization_reuses_values_and_fails_closed() {
        let mut vm = VM::new();
        let owner_id = vm.module_registry.iter().next().expect("bootstrapped owner module").0.clone();

        let string_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_string"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::String(Arc::from("cached")),
        };
        let string_first = vm.ensure_static_constant_materialized(&string_spec).expect("first String materialization");
        let string_value_first = vm.resolve_static_constant(string_first).expect("first String read");
        let string_second = vm.ensure_static_constant_materialized(&string_spec).expect("reused String materialization");
        let string_value_second = vm.resolve_static_constant(string_second).expect("reused String read");
        assert_eq!(string_first, string_second);
        assert_eq!(string_value_first, string_value_second, "String storage is reused by object identity");

        let large_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_large_int"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Int(StaticInt::new("999999999999999999999999999999".parse().unwrap())),
        };
        let large_first = vm.ensure_static_constant_materialized(&large_spec).expect("first LargeInt materialization");
        let large_value_first = vm.resolve_static_constant(large_first).expect("first LargeInt read");
        let large_second = vm.ensure_static_constant_materialized(&large_spec).expect("reused LargeInt materialization");
        let large_value_second = vm.resolve_static_constant(large_second).expect("reused LargeInt read");
        assert_eq!(large_first, large_second);
        assert_eq!(large_value_first, large_value_second, "LargeInt storage is reused by object identity");

        let unsupported_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id, "__static_test_deferred"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::DeferredStructural(DeferredStructuralKind::Tuple),
        };
        let unsupported_error = vm
            .ensure_static_constant_materialized(&unsupported_spec)
            .expect_err("deferred value fails closed");
        assert!(unsupported_error.to_string().contains(&unsupported_spec.id.to_string()));

        let missing_owner = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("missing_static_owner").unwrap(),
        ]));
        let missing_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(missing_owner, "missing"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Bool(true),
        };
        let missing_error = vm
            .ensure_static_constant_materialized(&missing_spec)
            .expect_err("missing owner returns an error");
        assert!(missing_error.to_string().contains(&missing_spec.id.to_string()));
    }

    #[test]
    fn sequence_materialization_builds_native_objects_and_roots_nested_children() {
        let mut vm = VM::new();
        let owner_id = vm.module_registry.iter().next().expect("bootstrapped owner module").0.clone();

        let vector_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_vector"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::Vector,
                elements: Arc::from([
                    MaterializationDescriptor::Int(StaticInt::new(1.into())),
                    MaterializationDescriptor::Int(StaticInt::new(2.into())),
                ]),
            },
        };
        let vector_reference = vm.ensure_static_constant_materialized(&vector_spec).expect("Vector materialization");
        let vector_value = vm.resolve_static_constant(vector_reference).expect("Vector owner value");
        let vector_object = vector_value.as_obj().expect("heap Vector");
        assert_eq!(vm.heap.vector(vector_object).elements(), &[Value::int(1), Value::int(2)]);

        let array_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_frozen_array"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::FrozenArray,
                elements: Arc::from([MaterializationDescriptor::Int(StaticInt::new(3.into()))]),
            },
        };
        let array_reference = vm.ensure_static_constant_materialized(&array_spec).expect("Array materialization");
        let array_value = vm.resolve_static_constant(array_reference).expect("Array owner value");
        let array_object = array_value.as_obj().expect("heap Array");
        assert!(vm.heap.array(array_object).is_frozen(), "const Array is frozen before owner publication");
        assert_eq!(vm.heap.array(array_object).get(0), Some(Value::int(3)));
        assert_eq!(
            vm.heap.array_mut(array_object).set(0, Value::int(4)),
            Err(crate::heap::ArrayMutationError::Frozen)
        );

        let large: num_bigint::BigInt = "999999999999999999999999999999999999".parse().unwrap();
        let nested_spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_nested_sequence"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::FrozenArray,
                elements: Arc::from([MaterializationDescriptor::Sequence {
                    kind: SequenceMaterializationKind::Vector,
                    elements: Arc::from([
                        MaterializationDescriptor::String(Arc::from("retained nested string")),
                        MaterializationDescriptor::Int(StaticInt::new(large.clone())),
                    ]),
                }]),
            },
        };
        let nested_reference = vm.ensure_static_constant_materialized(&nested_spec).expect("nested sequence materialization");
        let nested_value = vm.resolve_static_constant(nested_reference).expect("nested owner value");
        let nested_root = nested_value.as_obj().expect("heap Array root");
        let nested_vector = vm.heap.array(nested_root).get(0).unwrap().as_obj().expect("nested Vector");
        let nested_string = vm.heap.vector(nested_vector).get(0).unwrap().as_obj().expect("nested String");
        let nested_large = vm.heap.vector(nested_vector).get(1).unwrap().as_obj().expect("nested LargeInt");

        let repeated_reference = vm.ensure_static_constant_materialized(&nested_spec).expect("cached nested value");
        assert_eq!(repeated_reference, nested_reference);
        assert_eq!(vm.resolve_static_constant(repeated_reference).unwrap(), nested_value);

        vm.force_gc();
        assert!(vm.heap.as_array(nested_root).is_some(), "canonical owner cache roots the sequence root");
        assert!(vm.heap.as_vector(nested_vector).is_some(), "nested sequence traces its Vector child");
        assert!(matches!(vm.heap.get(nested_string), Object::Str(_)), "nested String survives forced GC");
        assert_eq!(vm.heap.as_large_int(nested_large), Some(&large), "nested LargeInt survives forced GC");
    }

    #[test]
    fn structural_sequence_materialization_preserves_values_labels_and_owner_identity() {
        let mut vm = VM::new();
        let owner_id = vm.module_registry.iter().next().expect("bootstrapped owner module").0.clone();
        let key = telos_semantic::field_key::FieldKey::symbol("pair");
        let spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id, "__static_test_structural_sequence"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::Vector,
                elements: Arc::from([MaterializationDescriptor::Pack {
                    positionals: Arc::from([MaterializationDescriptor::Tuple(Arc::from([
                        MaterializationDescriptor::Int(StaticInt::Small(7)),
                        MaterializationDescriptor::String(Arc::from("retained")),
                    ]))]),
                    labeled: Arc::from([(
                        Arc::from("named"),
                        MaterializationDescriptor::Record(Arc::from([(key.clone(), MaterializationDescriptor::Int(StaticInt::Small(8)))])),
                    )]),
                }]),
            },
        };
        let reference = vm.ensure_static_constant_materialized(&spec).expect("structural sequence materialization");
        let value = vm.resolve_static_constant(reference).unwrap();
        let repeated = vm.ensure_static_constant_materialized(&spec).unwrap();
        assert_eq!(vm.resolve_static_constant(repeated).unwrap(), value, "owner value must be reused");
        let pack = vm.heap.vector(value.as_obj().unwrap()).elements()[0];
        let label = vm.interner.find("named").unwrap();
        // Per TDR-0111, proper `Pack` values are retired and materialize as canonical `Tuple`s.
        let view = vm.tuple_view_value(pack).expect("materialized Tuple");
        let tuple = view.values()[0];
        let record = view.get_label(label).unwrap();
        let tuple_values = vm.tuple_view_value(tuple).expect("materialized Tuple").values();
        assert_eq!(tuple_values[0], Value::int(7));
        assert!(matches!(vm.heap.get(tuple_values[1].as_obj().unwrap()), Object::Str(_)));
        assert_eq!(vm.record_view_value(record).expect("materialized Record").entries(), vec![(key, Value::int(8))]);
        assert_eq!(vm.temp_root_depth(), 0, "owner publication releases temporary roots");
    }

    #[test]
    fn labeled_tuple_materialization_preserves_lanes_and_owner_identity() {
        use MaterializationDescriptor as M;
        use StaticConstantRuntimeDescriptor as D;
        let mut vm = VM::new();
        let owner = vm.module_registry.iter().next().unwrap().0.clone();
        let descriptor = M::LabeledTuple {
            positionals: Arc::from([M::Int(StaticInt::Small(7))]),
            labeled: Arc::from([(Arc::from("z"), M::Int(StaticInt::Small(8))), (Arc::from("a"), M::Int(StaticInt::Small(9)))]),
        };
        let runtime = D::LabeledTuple {
            positionals: Arc::from([D::Materialized(M::Int(StaticInt::Small(7)))]),
            labeled: Arc::from([
                (Arc::from("z"), D::Materialized(M::Int(StaticInt::Small(8)))),
                (Arc::from("a"), D::Materialized(M::Int(StaticInt::Small(9)))),
            ]),
        };
        for (name, runtime_descriptor) in [("__labeled_tuple_plain", None), ("__labeled_tuple_recursive", Some(Arc::new(runtime)))] {
            let spec = StaticConstantLoweringSpec {
                id: StaticConstantId::new(owner.clone(), name),
                descriptor: descriptor.clone(),
                runtime_descriptor,
            };
            let reference = vm.ensure_static_constant_materialized(&spec).unwrap();
            let value = vm.resolve_static_constant(reference).unwrap();
            let repeated = vm.ensure_static_constant_materialized(&spec).unwrap();
            assert_eq!(vm.resolve_static_constant(repeated).unwrap(), value);
            vm.force_gc();
            let view = vm.tuple_view_value(value).unwrap();
            assert_eq!(view.positionals(), vec![Value::int(7)]);
            assert_eq!(
                view.labeled_entries(),
                vec![(vm.interner.find("z").unwrap(), Value::int(8)), (vm.interner.find("a").unwrap(), Value::int(9))]
            );
        }
        assert_eq!(vm.temp_root_depth(), 0);
    }

    #[test]
    fn static_family_allocations_publish_only_after_the_enclosing_value_succeeds() {
        use StaticConstantRuntimeDescriptor as D;

        let (mut vm, entry) =
            VM::run_inline_for_test("const data Counter(_ count: Int)\nconst counter = Counter(42)\nconst first = &counter.count\nlet live: Dynamic = first");
        let module = entry.expect("initialize Counter and its getter");
        let owner = vm.heap.module(module).id.clone();
        let first = vm.static_constant_spec(&owner, "first").unwrap();
        let mut fresh = first.runtime_descriptor.as_deref().unwrap().clone();
        let D::BoundFamily { allocation, .. } = &mut fresh else {
            panic!("expected a static getter")
        };
        allocation.ordinal += 1;
        let id = allocation.clone();
        let depth = vm.temp_root_depth();
        let existing = vm.heap.module(module).static_family_allocations.len();
        let invalid = D::Materialized(MaterializationDescriptor::DeferredStructural(DeferredStructuralKind::Tuple));
        let bad = D::Tuple(Arc::from([fresh.clone(), invalid]));
        assert!(vm.materialize_runtime_descriptor(&bad, &owner).is_err());
        assert_eq!(vm.temp_root_depth(), depth);
        assert_eq!(vm.heap.module(module).static_family_allocations.len(), existing);
        assert!(!vm.heap.module(module).static_family_allocations.contains_key(&id));
        vm.force_gc();

        let good = D::Tuple(Arc::from([fresh.clone(), fresh]));
        let tuple = vm.materialize_runtime_descriptor(&good, &owner).unwrap();
        let published = vm.heap.module(module).static_family_allocations[&id];
        assert_eq!(vm.tuple_view_value(tuple).unwrap().values(), &[published, published]);
        assert_eq!(vm.heap.module(module).static_family_allocations.len(), existing + 1);
        vm.truncate_temp_roots(depth);
        vm.force_gc();
        let get = vm.get_or_intern("get()");
        assert_eq!(vm.send_dynamic(published, get, &[]).unwrap(), Value::int(42));
    }

    #[test]
    fn failed_sequence_materialization_does_not_publish_partial_owner_value() {
        let mut vm = VM::new();
        let owner_id = vm.module_registry.iter().next().expect("bootstrapped owner module").0.clone();
        let spec = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_failed_sequence"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::FrozenArray,
                elements: Arc::from([
                    MaterializationDescriptor::String(Arc::from("temporary child")),
                    MaterializationDescriptor::DeferredStructural(DeferredStructuralKind::Tuple),
                ]),
            },
        };
        let name = vm.get_or_intern(spec.id.name());
        let error = vm
            .ensure_static_constant_materialized(&spec)
            .expect_err("unsupported nested child fails the complete owner materialization");
        assert!(error.to_string().contains(&spec.id.to_string()));
        let owner = vm.module_registry.get(&owner_id).expect("owner module").object;
        assert!(
            !vm.heap.module(owner).static_constants.contains_key(&name),
            "partial roots never enter the owner cache"
        );
        assert_eq!(vm.temp_root_depth(), 0, "failed materialization restores its temporary-root depth");

        let valid = StaticConstantLoweringSpec {
            id: StaticConstantId::new(owner_id.clone(), "__static_test_after_failed_sequence"),
            runtime_descriptor: None,
            descriptor: MaterializationDescriptor::Sequence {
                kind: SequenceMaterializationKind::FrozenArray,
                elements: Arc::from([MaterializationDescriptor::Int(StaticInt::new(7.into()))]),
            },
        };
        let valid_reference = vm.ensure_static_constant_materialized(&valid).expect("valid retry after failure");
        let valid_value = vm.resolve_static_constant(valid_reference).expect("valid owner value");
        let valid_object = valid_value.as_obj().expect("heap Array");
        assert!(matches!(vm.heap.get(valid_object), Object::Array(array) if array.is_frozen() && array.get(0) == Some(Value::int(7))));
        assert_eq!(vm.temp_root_depth(), 0, "successful retry also restores its temporary-root depth");
    }
}
