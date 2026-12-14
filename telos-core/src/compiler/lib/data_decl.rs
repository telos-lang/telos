//! Data declaration lowering to Bytecode::Data, FinalizeData (Part 4).

use crate::bytecode::Bytecode;
use crate::compiler::lib::Compiler;
use crate::compiler::lib::error::CompilerError;
use crate::value::Value;
use std::sync::Arc;
use telos_ast::ast::DataDef;

impl<'vm> Compiler<'vm> {
    /// Binds an intrinsic structural data declaration to its existing runtime
    /// class. The semantic declaration is an authored facade anchor only: no
    /// class or data descriptor is allocated by this path.
    pub(crate) fn compile_intrinsic_runtime_data(&mut self, data_def: &DataDef) -> Result<(), CompilerError> {
        let module = self.vm.heap.module(self.module).id.clone();
        let declaration = telos_modules::DeclarationId::new(module.clone(), data_def.name.clone().into_boxed_str());
        let lowering = self.lowering();
        let facade = lowering
            .and_then(|lowering| lowering.intrinsic_runtime_facades.iter().find(|facade| facade.declaration == declaration))
            .cloned();

        let Some(facade) = facade else {
            let has_generic_semantics = lowering.is_some_and(|lowering| {
                if data_def.is_sum() {
                    lowering.enums.iter().any(|spec| spec.owner == declaration)
                } else {
                    lowering.data_decls.iter().any(|spec| spec.owner == declaration)
                }
            });
            if !has_generic_semantics {
                return Err(CompilerError::MissingIntrinsicRuntimeFacadeSemantics(data_def.name.clone()));
            }

            return if data_def.is_sum() {
                self.compile_enum(data_def)
            } else {
                self.compile_data(data_def)
            };
        };

        let name_sym = self.vm.interner.intern(&data_def.name);
        let class = match facade.owner {
            telos_semantic::declarations::IntrinsicRuntimeOwner::Tuple => self.vm.universe.classes.tuple_class,
            telos_semantic::declarations::IntrinsicRuntimeOwner::Record => self.vm.universe.classes.record_class,
            telos_semantic::declarations::IntrinsicRuntimeOwner::Pack => {
                return Err(CompilerError::Message("Pack runtime owner is retired".into()));
            }
        };

        self.known_globals.insert(name_sym);
        self.declare_global(name_sym, false)?;
        let class_idx = self.add_constant(Value::obj(class), data_def.range)?;
        self.emit(Bytecode::Constant(class_idx), data_def.range);
        self.emit_native_route_arms(self.collect_native_route_arms(&facade.declaration), data_def.range)?;
        self.install_accepted_inherent_impl_members(&facade.declaration)?;
        self.emit(Bytecode::FinalizeClass, data_def.range);
        let name_idx = self.add_constant(Value::symbol(name_sym), data_def.range)?;
        self.emit(Bytecode::DefineGlobal(name_idx), data_def.range);
        Ok(())
    }

    /// Compiles a data declaration into runtime data behavior class and descriptor.
    pub fn compile_data(&mut self, data_def: &DataDef) -> Result<(), CompilerError> {
        let name_sym = self.vm.interner.intern(&data_def.name);
        self.known_globals.insert(name_sym);

        // 1. Locate DataDeclarationLoweringSpec from semantic lowering
        let module_id = self.vm.heap.module(self.module).id.clone();
        let spec = self
            .lowering()
            .and_then(|lowering| {
                lowering
                    .data_decls
                    .iter()
                    .find(|d| d.owner.module == module_id && d.owner.name.as_ref() == data_def.name)
                    .cloned()
            })
            .ok_or(CompilerError::MissingDataLoweringSemantics(data_def.range))?;

        // Data products admit declared-body chains only on exact, ordinary
        // source methods installed by their unconditional inherent impls.
        // No provider, hidden layout or class-wide mediation is authorized here.
        if let Some(plan) = self.checked_attribute_plan(&spec.owner, data_def.range, true)? {
            use crate::compiler::attribute_plan::ChainBody;
            let supported = |target: &telos_semantic::identity::CallableId| {
                target.side == telos_semantic::identity::DispatchSide::Instance
                    && self.inherent_impl_specs.get(&spec.owner).into_iter().flatten().any(|implementation| {
                        !implementation.is_conditional
                            && implementation.members.iter().any(|member| {
                                &member.callable == target
                                    && self
                                        .inherent_impl_defs
                                        .get(&implementation.id)
                                        .and_then(|source| source.members.get(member.source_member_index))
                                        .and_then(|source| source.behavior())
                                        .is_some_and(
                                            |behavior| matches!(behavior, telos_ast::ast::BehaviorMember::Method(method) if method.body.is_executable()),
                                        )
                            })
                    })
            };
            if !plan.class_wide_mediators().is_empty()
                || !plan.hidden_slots().is_empty()
                || plan
                    .chains()
                    .any(|(target, chain)| !matches!(&chain.body, ChainBody::Declared) || !supported(target))
            {
                return Err(CompilerError::AttributePlanConflict {
                    code: "attribute.executable-target-unsupported",
                    message: "data attribute chains require an unconditional inherent instance method with a declared body".into(),
                    range: data_def.range,
                });
            }
        }

        let spec_idx = self
            .functions
            .last_mut()
            .unwrap()
            .chunk
            .executable_semantics
            .add_data_spec(Arc::new(spec.clone()), data_def.range)?;

        // 2. Emit Data class allocation (pushes data class on stack)
        self.emit(Bytecode::Data(spec_idx), data_def.range);

        // 3. Install accepted inherent behavior while the data behavior class
        // remains on the stack. The helper uses target-owned semantic
        // provenance and does not alter data layout or representation.
        self.emit_native_route_arms(self.collect_native_route_arms(&spec.owner), data_def.range)?;
        self.install_accepted_inherent_impl_members(&spec.owner)?;

        let mut attached_any = false;
        for attribute in data_def
            .attributes
            .iter()
            .filter(|attribute| !super::class_decl::COMPILER_ONLY_ATTRS.contains(&attribute.name.as_str()))
        {
            attached_any = true;
            self.emit(Bytecode::Dup, attribute.range);
            self.emit_attribute_attach(attribute)?;
        }
        if let Some(components) = data_def.components() {
            for (index, component) in components.into_iter().enumerate() {
                let key = format!("c:{index}");
                for attribute in component
                    .attributes
                    .iter()
                    .filter(|attribute| !super::class_decl::COMPILER_ONLY_ATTRS.contains(&attribute.name.as_str()))
                {
                    attached_any = true;
                    self.emit(Bytecode::Dup, attribute.range);
                    self.emit_data_component_attribute_attach(&key, attribute)?;
                }
            }
        }
        if attached_any {
            self.emit(Bytecode::Dup, data_def.range);
            self.emit_freeze_attributes(data_def.range)?;
        }

        // 4. Finalize data class
        self.emit(Bytecode::FinalizeData(spec_idx), data_def.range);

        // 5. Define global slot for the data class
        self.declare_global(name_sym, false)?;
        let name_idx = self.add_constant(Value::symbol(name_sym), data_def.range)?;
        self.emit(Bytecode::DefineGlobal(name_idx), data_def.range);

        Ok(())
    }
}
