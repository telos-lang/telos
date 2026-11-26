//! VM execution and binding support for associated targets and families (Part 4).

use crate::error::RuntimeError;
use crate::heap::ClassId;
use crate::modules::semantic_lowering::{ExecutableInvocationTarget, ExecutableRestMode};
use crate::value::Value;
use crate::vm::{ClassKey, VM};
use telos_modules::DeclarationId;

/// Statically bound behavioral associated target resolved in one dispatch world.
#[derive(Clone, Debug)]
pub(crate) struct ResolvedBehavioralAssociatedTarget {
    pub receiver: Value,
    pub binding: super::dispatch_world::WorldMethodBinding,
}

impl VM {
    /// Resolves a canonical Universe declaration through its complete semantic
    /// identity. A matching leaf name in another Universe module is not enough.
    pub fn resolve_universe_declaration_class(&self, decl: &DeclarationId) -> Option<ClassId> {
        let binding = telos_native_meta::UNIVERSE_BINDINGS
            .iter()
            .find(|binding| telos_semantic::core_surface::universe_declaration(binding.key) == *decl)?;
        Some(self.universe.classes.resolve(binding.key))
    }

    /// Returns whether `decl` names the hidden Option::None class whose source
    /// binding is the immediate absence value. Runtime export/read projection
    /// must preserve that value instead of replacing it with the class handle.
    pub(crate) fn is_canonical_none_singleton_binding(&self, decl: &DeclarationId) -> bool {
        self.resolve_universe_declaration_class(decl) == Some(self.universe.classes.none_class)
    }

    /// Resolves a DeclarationId to its runtime ClassId.
    pub fn resolve_declaration_class(&self, decl: &DeclarationId) -> Result<ClassId, RuntimeError> {
        // 1. Check canonical product/ADT registries whose behavior classes do
        // not necessarily live in the ordinary named-class table.
        if let Some(class) = self.data_registry.behavior_class_for_declaration(decl) {
            return Ok(class);
        }
        if let Some(enum_id) = self.adt_registry.enum_by_declaration(decl) {
            if let Some(desc) = self.adt_registry.enum_descriptor(enum_id) {
                return Ok(desc.root_class);
            }
        }

        // 2. Check exact canonical Universe declaration identity. Do not
        // reconstruct a resolved declaration from leaf spelling.
        if decl.module.project.is_universe()
            && let Some(class_id) = self.resolve_universe_declaration_class(decl)
        {
            return Ok(class_id);
        }

        // 3. Check module registry.
        if let Some(record) = self.module_registry.get(&decl.module) {
            let name_sym = self.interner.find(&decl.name);
            if let Some(sym) = name_sym {
                let key = ClassKey {
                    module: record.object,
                    name: sym,
                };
                if let Some(&class_id) = self.classes.get(&key) {
                    return Ok(class_id);
                }
            }
        }

        Err(RuntimeError::Message(format!(
            "unable to resolve declaration class for `{}` in module `{}`",
            decl.name, decl.module
        )))
    }

    /// Binds an exact behavioral associated target against one captured dispatch world.
    ///
    /// Per invariant I-RT-4 and TD-WORLD-DIRECT-BINDING-LATEST:
    /// - Direct address lookup on defining owner class/metaclass (or module behavior row) in `capture.world()`.
    /// - Receiver bound to lookup_owner class object (or module object).
    /// - No hierarchy walk, no family-base search, no rest candidate ranking, no dNU, no visibility check.
    pub(crate) fn bind_behavioral_associated_target_in_world(
        &mut self,
        target: &ExecutableInvocationTarget,
        capture: &super::send::DispatchWorldCapture,
    ) -> Result<ResolvedBehavioralAssociatedTarget, RuntimeError> {
        match target {
            ExecutableInvocationTarget::Behavioral {
                lookup_owner,
                callable,
                operation: _,
                rest_mode,
            } => {
                if callable.is_module_function() {
                    let module_id = callable.owner.module();
                    let module_object = self
                        .module_registry
                        .get(module_id)
                        .ok_or_else(|| {
                            RuntimeError::Message(format!(
                                "module function `{}` owner module `{}` is not registered in VM",
                                callable.selector, module_id
                            ))
                        })?
                        .object;
                    let method =
                        self.detached_method_objects.get(callable).copied().ok_or_else(|| {
                            RuntimeError::Message(format!("detached module function `{}` in `{}` is unavailable", callable.selector, module_id))
                        })?;
                    // Resolve module behavior through the captured world's module
                    // behavior row (TD-WORLD-MODULE-TABLE, TD-WORLD-DIRECT-BINDING-LATEST).
                    // Typed route arms are entered through their route head and
                    // capture-time arm array.
                    let binding = if let Some(holder) = self.heap.module(module_object).behavior_class {
                        let selector = self.heap.method(method).signature.selector;
                        if matches!(self.heap.method(method).route.as_deref(), Some(crate::method::MethodRoute::Arm(_))) {
                            capture
                                .world()
                                .local_method(holder, selector)
                                .filter(|binding| matches!(self.heap.method(binding.head()).route.as_deref(), Some(crate::method::MethodRoute::Head { .. })))
                                .unwrap_or(super::dispatch_world::WorldMethodBinding::Direct(method))
                        } else {
                            capture
                                .world()
                                .local_method(holder, selector)
                                .unwrap_or(super::dispatch_world::WorldMethodBinding::Direct(method))
                        }
                    } else {
                        super::dispatch_world::WorldMethodBinding::Direct(method)
                    };
                    return Ok(ResolvedBehavioralAssociatedTarget {
                        receiver: Value::obj(module_object),
                        binding,
                    });
                }
                let receiver_class = self.resolve_declaration_class(lookup_owner)?;
                let binding = if callable.conformance_owner().is_some() {
                    // Conformance witnesses are detached methods, not class
                    // dictionary entries. The semantic selection was already
                    // frozen by lowering; runtime only retrieves that handle.
                    let method = self
                        .detached_method_objects
                        .get(callable)
                        .copied()
                        .ok_or_else(|| RuntimeError::Message(format!("detached conformance method `{}` is unavailable", callable.selector)))?;
                    super::dispatch_world::WorldMethodBinding::capture(&self.heap, method)
                } else {
                    let defining_class = self.resolve_declaration_class(callable.owner.declaration())?;

                    // Behavioral associated methods live on the defining class's metaclass (class-side)
                    let defining_metaclass = self.heap.class(defining_class).class;

                    let selector_sym = self.get_or_intern(&callable.selector.to_string());
                    let binding = match rest_mode {
                        ExecutableRestMode::None => capture.world().local_method(defining_metaclass, selector_sym),
                        ExecutableRestMode::Positional | ExecutableRestMode::Labeled | ExecutableRestMode::Complete => {
                            capture.world().local_rest_method(defining_metaclass, selector_sym)
                        }
                    };

                    binding.ok_or_else(|| {
                        RuntimeError::Message(format!(
                            "associated method `{}` not found on defining class `{}`",
                            callable.selector,
                            callable.owner.declaration().name
                        ))
                    })?
                };

                Ok(ResolvedBehavioralAssociatedTarget {
                    receiver: Value::obj(receiver_class),
                    binding,
                })
            }
            ExecutableInvocationTarget::VariantConstructor { variant } => Err(RuntimeError::Message(format!(
                "bind_behavioral_associated_target called on variant constructor `{}`",
                variant.selector
            ))),
            ExecutableInvocationTarget::DataConstructor { constructor, .. } => Err(RuntimeError::Message(format!(
                "bind_behavioral_associated_target called on data constructor `{}`",
                constructor.owner.name
            ))),
            ExecutableInvocationTarget::DataComponent { component, .. } => Err(RuntimeError::Message(format!(
                "bind_behavioral_associated_target called on data component `{}#{}`",
                component.owner.name, component.index
            ))),
        }
    }
}
