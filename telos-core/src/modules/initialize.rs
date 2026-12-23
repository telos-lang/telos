//! DAG Module Initializer with fail-fast startup and sticky failure propagation.

use crate::error::{ModuleInitializationError, PhError, PhResult, RuntimeError, VmDriveError, VmDriveResult};
use crate::heap::RuntimeAttributeRegistration;
use crate::modules::compile::CompiledProgram;
use crate::modules::registry::{ModuleFailure, ModuleFailureRef, ModuleState};
use crate::vm::VM;
use std::sync::Arc;
use telos_modules::ModuleId;

impl VM {
    /// Returns the committed registration catalog of an initialized module.
    ///
    /// Unknown and unfinished modules return `None`. An initialized module
    /// with no registrations returns an empty slice. Entries retain canonical
    /// application and declaration identity in publication order. Frameworks
    /// own key equality, lookup and duplicate policy.
    pub fn attribute_registrations(&self, id: &ModuleId) -> Option<&[RuntimeAttributeRegistration]> {
        let record = self.module_registry.get(id)?;
        (record.state == ModuleState::Initialized).then(|| self.heap.module(record.object).attribute_registrations.as_slice())
    }

    /// Initializes all modules in `program` following its deterministic topological dependency-first order.
    pub fn initialize_program(&mut self, program: &CompiledProgram) -> VmDriveResult<()> {
        self.reject_if_terminal()?;
        self.validate_program_compile_mode(program)?;
        for module_id in &program.initialization_order {
            self.initialize_single_module(program, module_id)?;
            self.bind_non_universe_metadata_callables(program)?;
        }
        Ok(())
    }

    /// Initializes one module, ensuring all its declared runtime dependencies are Initialized first.
    pub fn initialize_single_module(&mut self, program: &CompiledProgram, id: &ModuleId) -> VmDriveResult<()> {
        self.reject_if_terminal()?;
        self.validate_program_compile_mode(program)?;
        let record = self
            .module_registry
            .get(id)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not found in registry")))?;

        match record.state {
            ModuleState::Initialized => return Ok(()),
            ModuleState::Initializing => {
                return Err(PhError::Runtime(RuntimeError::Internal(format!(
                    "InternalModuleOrderViolation: cyclic or re-entrant initialization of module {id}"
                )))
                .into());
            }
            ModuleState::Failed => {
                let failure = record.failure.clone().unwrap_or_else(|| {
                    Arc::new(ModuleFailure::Initializer {
                        cause: Arc::new(PhError::Runtime(RuntimeError::Internal(format!("module {id} failed")))),
                    })
                });
                return Err(self.build_initialization_error(id, failure).into());
            }
            ModuleState::Prepared => {}
        }

        // Verify all runtime dependencies in deterministic topological order
        if let Some(linked_mod) = program.linked.modules.get(id) {
            for dep_id in &linked_mod.runtime_dependencies {
                let dep_state = self.module_registry.get(dep_id).map(|r| r.state);
                match dep_state {
                    None => {
                        return Err(RuntimeError::Internal(format!("dependency {dep_id} not found in registry")).into());
                    }
                    Some(ModuleState::Initialized) => continue,
                    Some(ModuleState::Failed) => {
                        let dep_record = self.module_registry.get(dep_id).unwrap();
                        let dep_failure = dep_record.failure.clone().unwrap_or_else(|| {
                            Arc::new(ModuleFailure::Initializer {
                                cause: Arc::new(PhError::Runtime(RuntimeError::Internal(format!("dependency {dep_id} failed")))),
                            })
                        });
                        let failure = Arc::new(ModuleFailure::Dependency {
                            dependency: dep_id.clone(),
                            cause: dep_failure,
                        });
                        let rec = self.module_registry.get_mut(id).unwrap();
                        rec.state = ModuleState::Failed;
                        rec.failure = Some(Arc::clone(&failure));
                        return Err(self.build_initialization_error(id, failure).into());
                    }
                    Some(ModuleState::Initializing) | Some(ModuleState::Prepared) => {
                        return Err(PhError::Runtime(RuntimeError::Internal(format!(
                            "InternalModuleOrderViolation: dependency {dep_id} is not initialized before dependent module {id}"
                        )))
                        .into());
                    }
                }
            }
        }

        // Transition -> Initializing
        self.module_registry.get_mut(id).unwrap().state = ModuleState::Initializing;

        let obj = self.module_registry.get(id).unwrap().object;
        let closure = self.heap.module(obj).closure;

        if let Some(closure) = closure {
            if let Err(err) = self.run_in_module(obj, closure) {
                match err {
                    VmDriveError::Fatal(fault) => {
                        // The terminal VM retains the fatal authority; no guest
                        // module failure may wrap or replace it.
                        self.module_registry.get_mut(id).unwrap().state = ModuleState::Failed;
                        return Err(VmDriveError::Fatal(fault));
                    }
                    VmDriveError::Resource(termination) => {
                        self.module_registry.get_mut(id).unwrap().state = ModuleState::Failed;
                        return Err(VmDriveError::Resource(termination));
                    }
                    VmDriveError::Guest(err) => {
                        self.report_runtime_error(&err);
                        let failure = Arc::new(ModuleFailure::Initializer { cause: Arc::new(err) });
                        let rec = self.module_registry.get_mut(id).unwrap();
                        rec.state = ModuleState::Failed;
                        rec.failure = Some(Arc::clone(&failure));
                        return Err(self.build_initialization_error(id, failure).into());
                    }
                }
            }
        }

        if let Err(err) = self.publish_module_attribute_registrations(id) {
            self.report_runtime_error(&err);
            let failure = Arc::new(ModuleFailure::Initializer { cause: Arc::new(err) });
            let rec = self.module_registry.get_mut(id).unwrap();
            rec.state = ModuleState::Failed;
            rec.failure = Some(Arc::clone(&failure));
            return Err(self.build_initialization_error(id, failure).into());
        }

        // Transition -> Initialized only after registration publication has
        // committed. A failed publication leaves no partial catalog entries.
        self.module_registry.get_mut(id).unwrap().state = ModuleState::Initialized;
        Ok(())
    }

    pub(crate) fn publish_module_attribute_registrations(&mut self, id: &ModuleId) -> PhResult<()> {
        let module = self
            .module_registry
            .get(id)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("module {id} not found while publishing attribute registrations")))?;
        let specs = self
            .heap
            .module(module)
            .lowering
            .as_ref()
            .map(|lowering| lowering.attribute_registrations.to_vec())
            .unwrap_or_default();
        if specs.is_empty() {
            return Ok(());
        }

        let root_depth = self.temp_root_depth();
        let staged = (|| -> PhResult<Vec<RuntimeAttributeRegistration>> {
            let mut registrations = Vec::new();
            registrations.try_reserve_exact(specs.len()).map_err(|_| RuntimeError::ResourceLimit)?;
            for spec in specs {
                let owner = format!("attribute registration @{} for {}", spec.application.name, spec.target.selector.encode());
                let key = self.materialize_runtime_descriptor(&spec.key, &owner)?;
                let metadata = self.materialize_runtime_descriptor(&spec.metadata, &owner)?;
                registrations.push(RuntimeAttributeRegistration {
                    application: spec.application,
                    target: spec.target,
                    evidence: spec.evidence,
                    key,
                    metadata,
                });
            }
            Ok(registrations)
        })();

        match staged {
            Ok(registrations) => {
                self.heap.module_mut(module).attribute_registrations = registrations;
                self.truncate_temp_roots(root_depth);
                Ok(())
            }
            Err(error) => {
                self.truncate_temp_roots(root_depth);
                Err(error)
            }
        }
    }

    fn build_initialization_error(&self, id: &ModuleId, failure: ModuleFailureRef) -> PhError {
        let mut full_chain = vec![id.clone()];
        let mut current = failure.as_ref();
        while let ModuleFailure::Dependency { dependency, cause } = current {
            full_chain.push(dependency.clone());
            current = cause.as_ref();
        }

        let obj = self.module_registry.get(id).map(|r| r.object);
        let (display_name, source) = if let Some(obj) = obj {
            let m = self.heap.module(obj);
            (m.name.clone(), m.source_at(0).map(|s| s.as_ref().clone()))
        } else {
            (id.to_string(), None)
        };

        PhError::from(ModuleInitializationError {
            id: id.clone(),
            display_name,
            source,
            failure,
            chain: full_chain,
        })
    }
}
