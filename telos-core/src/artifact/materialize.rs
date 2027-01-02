//! Relocation of a validated portable executable into one fresh VM heap.

use crate::bytecode::Bytecode;
use crate::callable::{Callable, UpvalueDescriptor};
use crate::chunk::Chunk;
use crate::error::{PhError, PhResult, RuntimeError, VmBootstrapError};
use crate::heap::{ClosureObject, Object};
use crate::method::{
    InheritedMethodAliasRuntime, InheritedMethodAliasTarget, MemberVisibility, MethodKind, MethodObject, RestLayout, RestMode, RuntimeAccessOrigin, Signature,
    SignatureKind,
};
use crate::parameters::{ParameterShape, RestKind};
use crate::value::{Value, normalize_bigint};
use crate::vm::{ClassKey, ClassLayout, NativeInstallMode, VM};
use std::rc::Rc;
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_compiler_artifact::executable::constant::{
    ConstantRecipeV1, InheritedAliasTargetV1, MethodBodyV1, MethodRecipeV1, MethodSignatureKindV1, MethodSignatureV1, RestModeV1, StableClassRefV1,
    VisibilityV1,
};
use telos_compiler_artifact::executable::module::PortableClassAllocationV1;
use telos_compiler_artifact::executable::prototype::{ConstantId, PrototypeId, PrototypeOwnerV1, RestKindV1, UpvalueCaptureV1};
use telos_type_meta::identity::{StableCallableRef, StableDispatchSide};

use super::validate::ValidatedExecutableImage;

fn internal(message: impl Into<String>) -> PhError {
    RuntimeError::Internal(message.into()).into()
}

fn interception_handler_kind(
    kind: &telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerKindV1,
) -> crate::modules::semantic_lowering::InterceptionHandlerKind {
    use crate::modules::semantic_lowering::InterceptionHandlerKind;
    use telos_compiler_artifact::executable::semantic::PortableInterceptionHandlerKindV1;
    match kind {
        PortableInterceptionHandlerKindV1::Interceptor => InterceptionHandlerKind::Interceptor,
        PortableInterceptionHandlerKindV1::Transformer => InterceptionHandlerKind::Transformer,
    }
}

/// Failures while resolving a foreign method reference through an installed
/// dependency's canonical callable registry.
#[derive(Debug, thiserror::Error, Eq, PartialEq)]
enum DetachedMethodResolutionError {
    /// The reference uses an identity that cannot be converted to runtime identity.
    #[error("artifact.invalid-detached-method-reference {callable:?}: {reason}")]
    InvalidIdentity { callable: StableCallableRef, reason: String },
    /// The dependency has not installed the canonical callable target.
    #[error("artifact.missing-detached-method-target: dependency callable {callable:?} is not installed")]
    MissingTarget { callable: StableCallableRef },
    /// The registry contains a stale heap handle for the canonical callable.
    #[error("artifact.stale-detached-method-target: dependency callable {callable:?} has a stale object handle")]
    StaleTarget { callable: StableCallableRef },
    /// The registry maps the callable to an object outside the method category.
    #[error("artifact.detached-method-target-category-mismatch: dependency callable {callable:?} is not a method object")]
    TargetCategoryMismatch { callable: StableCallableRef },
}

/// Resolves a portable foreign-method reference through the canonical
/// dependency registry. It never constructs a replacement method object.
///
/// # Errors
///
/// Returns a typed failure when the stable identity cannot be resolved, the
/// dependency method is absent, or its registered object is not a method.
fn resolve_detached_method(vm: &VM, stable: &StableCallableRef) -> Result<crate::heap::ObjRef, DetachedMethodResolutionError> {
    let callable =
        telos_semantic::metadata::stable_identity::from_stable_callable(stable).map_err(|reason| DetachedMethodResolutionError::InvalidIdentity {
            callable: stable.clone(),
            reason,
        })?;
    let method = vm
        .detached_method_objects
        .get(&callable)
        .copied()
        .ok_or_else(|| DetachedMethodResolutionError::MissingTarget { callable: stable.clone() })?;
    let object = vm
        .heap
        .try_get(method)
        .ok_or_else(|| DetachedMethodResolutionError::StaleTarget { callable: stable.clone() })?;
    if !matches!(object, Object::Method(_)) {
        return Err(DetachedMethodResolutionError::TargetCategoryMismatch { callable: stable.clone() });
    }
    Ok(method)
}

pub(crate) fn bootstrap_vm(artifact: &crate::modules::canonical_artifact::LoadedUniverseArtifact) -> Result<VM, VmBootstrapError> {
    bootstrap_vm_with_output(artifact, Box::new(crate::vm::StdoutOutput))
}

/// Bootstraps a fresh VM from a validated Universe artifact, sending its
/// runtime output to `output`.
pub(crate) fn bootstrap_vm_with_output(
    artifact: &crate::modules::canonical_artifact::LoadedUniverseArtifact,
    output: Box<dyn crate::vm::RuntimeOutput>,
) -> Result<VM, VmBootstrapError> {
    let executable = artifact
        .executable()
        .ok_or_else(|| VmBootstrapError::Invariant("Universe artifact has no validated executable image".into()))?;
    let authority = telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&artifact.formal_image);
    let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(authority.clone());
    let mut vm = VM::new_kernel_with_output(output);
    vm.artifact_intrinsic_authority = authority;
    vm.materialize_universe_artifact_topology(&artifact.formal_image)
        .map_err(VmBootstrapError::Runtime)?;
    VM::install_native_runtime_on_artifact_topology(&mut vm, NativeInstallMode::DescriptorOnly)?;
    crate::native::install::refresh_registered_primitive_origins_from_artifact(&mut vm, &executable.image().native_anchors)
        .map_err(VmBootstrapError::Runtime)?;
    vm.install_semantic_metadata_bundle_with_snapshot(Arc::clone(&artifact.metadata), Some(Arc::clone(artifact.formal_image.snapshot())))
        .map_err(VmBootstrapError::Runtime)?;
    for (decl_id, _) in artifact.formal_image.snapshot().trait_headers.iter() {
        let stable_decl = telos_semantic::metadata::stable_identity::to_stable_declaration(decl_id);
        vm.typing_registry
            .register_declaration_identity(decl_id.module.clone(), decl_id.name.clone(), stable_decl);
    }
    project_universe_static_constants(&mut vm, artifact, executable).map_err(VmBootstrapError::Runtime)?;
    vm.materialize_universe_artifact_linkage(&artifact.formal_image)
        .map_err(VmBootstrapError::Runtime)?;
    ExecutableMaterializer::new(&mut vm, executable)
        .install()
        .map_err(VmBootstrapError::Execution)?;
    for (id, linked) in artifact.formal_image.linked().modules.iter() {
        vm.materialize_module_function_routes_for_module(id, &linked.interface)
            .map_err(VmBootstrapError::Runtime)?;
    }
    crate::native::install::install_source_owned_primitives_from_artifact(&mut vm, &executable.image().native_anchors).map_err(VmBootstrapError::Runtime)?;
    vm.bind_native_error_constructors();
    vm.bind_canonical_variant_aliases()?;
    vm.sync_universe_class_aliases()?;
    vm.bind_universe_metadata_callables().map_err(VmBootstrapError::Runtime)?;
    vm.bind_semantic_roots_from_universe_exports()?;
    vm.verify_canonical_none_global()?;
    vm.verify_canonical_error_surface()?;
    vm.universe.verify_invariants(&vm.heap).map_err(VmBootstrapError::Invariant)?;
    Ok(vm)
}

fn project_universe_static_constants(
    vm: &mut VM,
    artifact: &crate::modules::canonical_artifact::LoadedUniverseArtifact,
    executable: &super::validate::ValidatedExecutableImage,
) -> PhResult<()> {
    let image = &artifact.formal_image;
    let snapshot = image.snapshot();
    let projects = image.modules().linked().universe.as_ref();
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects);
    for id in image.linked().modules.keys() {
        let runtime_data_type_roots = crate::modules::semantic_lowering::runtime_data_type_roots_from_metadata(id, snapshot, &identity, &artifact.metadata)
            .map_err(|error| crate::error::RuntimeError::Internal(format!("Universe artifact Data type-root projection failed for {id}: {error}")))?;
        let static_constants = crate::modules::semantic_lowering::project_static_constants(
            id,
            snapshot,
            projects,
            &runtime_data_type_roots,
            &telos_semantic::static_value::EmptyStaticValueContractLookup,
            Some(executable.static_getters()),
        )
        .map_err(|error| crate::error::RuntimeError::Internal(format!("Universe artifact static-constant projection failed for {id}: {error}")))?;
        let object = vm
            .module_registry
            .get(id)
            .ok_or_else(|| crate::error::RuntimeError::Internal(format!("Universe artifact module {id} is not materialized")))?
            .object;
        let runtime_route_type_roots =
            crate::modules::semantic_lowering::runtime_route_type_roots_from_metadata(id, snapshot, &identity, &artifact.metadata)
                .map_err(|error| crate::error::RuntimeError::Internal(format!("Universe artifact route type-root projection failed for {id}: {error}")))?;
        let route_arms = crate::modules::semantic_lowering::project_route_arms(snapshot, id, &runtime_route_type_roots)
            .map_err(|error| crate::error::RuntimeError::Internal(format!("Universe artifact typed-route projection failed for {id}: {error}")))?;
        let (effective_route_arms, inherited_route_aliases) = crate::modules::semantic_lowering::project_effective_route_arms(
            snapshot,
            id,
            &runtime_route_type_roots,
            &route_arms,
            &std::collections::BTreeMap::new(),
        )
        .map_err(|error| crate::error::RuntimeError::Internal(format!("Universe artifact effective typed-route projection failed for {id}: {error}")))?;
        let mut lowering = crate::modules::semantic_lowering::ModuleLoweringSemantics::new(id.clone());
        lowering.static_constants = static_constants;
        lowering.route_arms = route_arms;
        lowering.effective_route_arms = effective_route_arms;
        lowering.inherited_route_aliases = inherited_route_aliases;
        lowering.callable_signatures = Arc::clone(&snapshot.callable_signatures);
        vm.heap.module_mut(object).lowering = Some(Arc::new(lowering));
    }
    Ok(())
}

/// Installs one validated package executable generation into a VM whose
/// module objects for that generation are already materialized (uninitialized)
/// and whose earlier generations are already initialized.
///
/// Initializers are attached to every package module and the eager schedule
/// runs in captured dependency order, exactly as for Universe.
pub(crate) fn install_package_executable(vm: &mut VM, executable: &ValidatedExecutableImage) -> crate::error::VmDriveResult<()> {
    ExecutableMaterializer::new(vm, executable).install()
}

struct ExecutableMaterializer<'a> {
    vm: &'a mut VM,
    executable: &'a ValidatedExecutableImage,
    image: &'a telos_compiler_artifact::executable::image::ExecutableImageV1,
    constants: Vec<Option<Value>>,
    callables: Vec<Option<Rc<Callable>>>,
    attribute_chains_by_constant: std::collections::HashMap<u32, Arc<crate::modules::semantic_lowering::AttributeExecutableChainLoweringSpec>>,
}

impl<'a> ExecutableMaterializer<'a> {
    fn new(vm: &'a mut VM, executable: &'a ValidatedExecutableImage) -> Self {
        let image = executable.image();
        Self {
            vm,
            executable,
            image,
            constants: vec![None; image.constants.len()],
            callables: vec![None; image.prototypes.len()],
            attribute_chains_by_constant: std::collections::HashMap::new(),
        }
    }

    fn install(mut self) -> crate::error::VmDriveResult<()> {
        // Admission is atomic: every certified route arm must resolve to its
        // certified runtime lowering before any class, method, or initializer
        // is installed, so a missing lowering never surfaces at first send.
        for arm in self.executable.route_arms() {
            self.certified_route_arm_lowering(arm)?;
        }
        self.install_class_authority()?;
        self.install_executable_attribute_lowering()?;

        // Every captured module owns a validated initializer, including modules
        // outside the eager bootstrap closure. Attach all of them now so a
        // later lazy/import-driven initialization remains source-free.
        for entry in self.image.modules.clone() {
            let module_id = telos_semantic::metadata::stable_identity::from_stable_module(&entry.identity).map_err(internal)?;
            let module = self
                .vm
                .module_registry
                .get(&module_id)
                .ok_or_else(|| internal(format!("artifact module {module_id} is not materialized")))?
                .object;
            if self.vm.heap.module(module).closure.is_some() {
                return Err(internal(format!("artifact module {module_id} already has an initializer closure")).into());
            }
            let closure = self.materialize_closure(entry.initializer, module, None, None)?;
            self.vm.heap.module_mut(module).closure = Some(closure);
        }

        // Trait default and other detached methods are reached only through
        // conformance selection, never class lookup; register them by callable.
        for detached in self.image.detached_methods.clone() {
            let callable = telos_semantic::metadata::stable_identity::from_stable_callable(&detached.callable).map_err(internal)?;
            let method = if let Some(method) = self.vm.detached_method_objects.get(&callable).copied() {
                method
            } else {
                let method = self
                    .materialize_constant(detached.method_constant)?
                    .as_obj()
                    .ok_or_else(|| internal("artifact detached method is not an object"))?;
                self.vm.detached_method_objects.insert(callable.clone(), method);
                method
            };
            if callable.is_module_function() {
                if let Some(module_ref) = self.vm.module_registry.get(callable.owner.module()).map(|record| record.object) {
                    self.vm.install_module_behavior_method(module_ref, method)?;
                }
            }
            self.vm.bind_detached_callable_metadata(&detached.callable, method)?;
        }

        let eager = self.image.bootstrap.eager_modules.clone();
        for entry in eager {
            let module_id = telos_semantic::metadata::stable_identity::from_stable_module(&entry.module).map_err(internal)?;
            let module = self
                .vm
                .module_registry
                .get(&module_id)
                .ok_or_else(|| internal(format!("artifact module {module_id} is not materialized")))?
                .object;
            let closure = self
                .vm
                .heap
                .module(module)
                .closure
                .ok_or_else(|| internal(format!("artifact module {module_id} has no materialized initializer")))?;
            self.vm.run_in_module(module, closure)?;
            // `impl` blocks attach methods after `FinalizeClass` bound the
            // class, so rebind each initialized module's classes before any
            // dependent module dispatches through them.
            let classes = self
                .vm
                .heap
                .module(module)
                .globals
                .iter()
                .filter_map(|value| value.as_obj())
                .filter(|object| self.vm.heap.as_class(*object).is_some())
                .collect::<Vec<_>>();
            for class in classes {
                self.vm.bind_metadata_for_class(class)?;
            }
            self.vm.publish_module_attribute_registrations(&module_id)?;
            self.vm.module_registry.get_mut(&module_id).expect("artifact module remains registered").state = crate::modules::registry::ModuleState::Initialized;
            self.vm.bind_canonical_variant_aliases().map_err(|error| internal(error.to_string()))?;
        }

        let deferred = self
            .image
            .bootstrap
            .deferred_modules
            .iter()
            .map(telos_semantic::metadata::stable_identity::from_stable_module)
            .collect::<Result<std::collections::BTreeSet<_>, _>>()
            .map_err(internal)?;
        for key in self.vm.artifact_preallocated_classes.keys() {
            let module_id = &self.vm.heap.module(key.module).id;
            if !deferred.contains(module_id) {
                return Err(internal(format!(
                    "artifact eager module {module_id} left preallocated class {} unconsumed",
                    self.vm.resolve_symbol(key.name)
                ))
                .into());
            }
        }
        Ok(())
    }

    /// Relocates validated executable attribute recipes and installs pending
    /// lowering authority into module lowering tables before initializers run.
    fn install_executable_attribute_lowering(&mut self) -> PhResult<()> {
        let Some(attr) = self.executable.attributes() else {
            return Ok(());
        };
        let relocated = super::semantic_materialize::materialize_executable_attribute_section(self.vm, attr)?;
        self.attribute_chains_by_constant = relocated.method_chains;

        let mut affected_modules = std::collections::BTreeSet::new();
        affected_modules.extend(relocated.representations.keys().cloned());
        affected_modules.extend(relocated.registrations.keys().cloned());
        affected_modules.extend(relocated.reflections.keys().cloned());

        for module_id in affected_modules {
            let module = self
                .vm
                .module_registry
                .get(&module_id)
                .ok_or_else(|| internal(format!("artifact attribute module {module_id} is not materialized")))?
                .object;
            let mut lowering = self
                .vm
                .heap
                .module(module)
                .lowering
                .as_ref()
                .map(|existing| (**existing).clone())
                .unwrap_or_else(|| crate::modules::semantic_lowering::ModuleLoweringSemantics::new(module_id.clone()));
            if let Some(reps) = relocated.representations.get(&module_id) {
                lowering.attribute_representations = reps.clone();
            }
            if let Some(regs) = relocated.registrations.get(&module_id) {
                lowering.attribute_registrations = regs.clone();
            }
            if let Some(refls) = relocated.reflections.get(&module_id) {
                lowering.declaration_reflections = refls.clone();
            }
            self.vm.heap.module_mut(module).lowering = Some(Arc::new(lowering));
        }

        // Preallocated source classes were created before module attribute
        // representations were installed into `lowering`. Install class storage
        // representations in ancestor-first preallocation order now so any
        // eager initializer sees the physical representation metadata.
        let preallocated: Vec<crate::heap::ClassId> = self.vm.artifact_preallocated_classes.values().copied().collect();
        for class_id in preallocated {
            self.vm.install_class_storage_representations_for_class(class_id)?;
        }

        Ok(())
    }

    fn install_class_authority(&mut self) -> PhResult<()> {
        use indexmap::IndexMap;
        use std::collections::HashSet;

        for recipe in &self.image.classes {
            let declaration = recipe.class.declaration.clone();
            let declaration_id = telos_semantic::metadata::stable_identity::from_stable_declaration(&declaration).map_err(internal)?;
            let name = declaration_id.name.to_string();
            self.vm
                .typing_registry
                .register_declaration_identity(declaration_id.module.clone(), name.clone().into_boxed_str(), declaration.clone());

            if let PortableClassAllocationV1::Primordial { role } = &recipe.allocation {
                let key_name = role
                    .strip_prefix("universe:")
                    .ok_or_else(|| internal(format!("invalid primordial role {role}")))?;
                let key = telos_native_meta::UniverseKey::from_name(key_name).ok_or_else(|| internal(format!("unknown primordial role {role}")))?;
                let class = self.vm.universe.classes.resolve(key);
                let target = match recipe.class.side {
                    StableDispatchSide::Instance => class,
                    StableDispatchSide::Class => self.vm.heap.class(class).class,
                };
                self.vm.typing_registry.register_nominal_binding(declaration, target);
                if recipe.class.side == StableDispatchSide::Instance {
                    self.install_primordial_policy(recipe, &declaration_id, class)?;
                }
                continue;
            }

            if recipe.class.side != StableDispatchSide::Instance {
                continue;
            }
            let module = self
                .vm
                .module_registry
                .get(&declaration_id.module)
                .ok_or_else(|| internal(format!("class owner module {} is absent", declaration_id.module)))?
                .object;
            let name_symbol = self.vm.interner.intern(&name);
            let class_side = self
                .image
                .classes
                .iter()
                .find(|candidate| candidate.class.declaration == recipe.class.declaration && candidate.class.side == StableDispatchSide::Class);
            let mut field_slots = IndexMap::new();
            for field in &recipe.fields {
                field_slots.insert(
                    self.vm.interner.intern(&field.name),
                    u16::try_from(field.slot).map_err(|_| internal("artifact instance field slot exceeds u16"))?,
                );
            }
            let mut static_field_slots = IndexMap::new();
            if let Some(class_side) = class_side {
                for field in &class_side.fields {
                    static_field_slots.insert(
                        self.vm.interner.intern(&field.name),
                        u16::try_from(field.slot).map_err(|_| internal("artifact static field slot exceeds u16"))?,
                    );
                }
            }
            let immutable_instance_slots = recipe
                .immutable_slots
                .iter()
                .map(|slot| u16::try_from(*slot).map_err(|_| internal("artifact immutable instance slot exceeds u16")))
                .collect::<Result<HashSet<_>, _>>()?;
            let immutable_static_slots = class_side
                .into_iter()
                .flat_map(|row| row.immutable_slots.iter())
                .map(|slot| u16::try_from(*slot).map_err(|_| internal("artifact immutable static slot exceeds u16")))
                .collect::<Result<HashSet<_>, _>>()?;
            let mut hidden_attribute_slots = std::collections::BTreeMap::new();
            if let Some(attr) = self.executable.attributes()
                && let Some(hidden_layout) = attr.hidden_layouts.iter().find(|row| row.class == recipe.class)
            {
                let base_field_count = recipe
                    .superclass
                    .as_ref()
                    .and_then(|parent| self.image.classes.iter().find(|candidate| candidate.class == *parent))
                    .map_or_else(
                        || {
                            self.vm
                                .class_parents
                                .get(&ClassKey { module, name: name_symbol })
                                .and_then(|key| self.vm.field_layouts.get(key))
                                .map_or(0, |layout| usize::from(layout.field_count))
                        },
                        |parent| parent.field_count as usize,
                    );
                let own_ordinary_fields = recipe.fields.iter().filter(|field| field.slot as usize >= base_field_count).count();
                for slot in &hidden_layout.slots {
                    let app_id = telos_semantic::artifact::attribute_import::import_application_id(
                        &slot.application,
                        &mut telos_type_meta::allocation::AllocationBudget::new(usize::MAX),
                    )
                    .map_err(|err| internal(format!("invalid hidden attribute application id: {err}")))?;
                    let offset = u16::try_from(base_field_count + own_ordinary_fields + slot.reservation_ordinal as usize)
                        .map_err(|_| internal("artifact hidden attribute slot offset exceeds u16"))?;
                    hidden_attribute_slots.insert((app_id, slot.key.as_str().into()), offset);
                }
            }
            self.vm.field_layouts.insert(
                ClassKey { module, name: name_symbol },
                ClassLayout {
                    name: name_symbol,
                    field_slots,
                    hidden_attribute_slots,
                    field_count: u16::try_from(recipe.field_count).map_err(|_| internal("artifact instance field count exceeds u16"))?,
                    static_field_slots,
                    static_field_count: u16::try_from(class_side.map_or(0, |row| row.field_count))
                        .map_err(|_| internal("artifact static field count exceeds u16"))?,
                    immutable_instance_fields: HashSet::new(),
                    immutable_static_fields: HashSet::new(),
                    immutable_instance_slots,
                    immutable_static_slots,
                    abstract_members: HashSet::new(),
                    is_base: recipe.is_base,
                    is_abstract: recipe.is_abstract,
                    declared_at: SourceRange::default(),
                },
            );
        }

        // Portable semantic recipes are relocated while callables are built,
        // before any module initializer executes. Preallocate every validated
        // source-owned nominal now so those recipes resolve exact ClassIds.
        self.preallocate_source_classes()?;
        Ok(())
    }

    /// Publishes the validated class policy of one primordial recipe onto its
    /// kernel object and metaclass.
    ///
    /// Bootstrap flags only seed these objects so they can act as parents
    /// before guest code runs. The image recipe has already been validated
    /// against canonical semantic policy, so it is the authority here: the
    /// seed is overwritten, never trusted. Metaclasses inherit base and
    /// sealed policy and stay non-abstract.
    fn install_primordial_policy(
        &mut self,
        recipe: &telos_compiler_artifact::executable::module::PortableClassRecipeV2,
        declaration_id: &telos_semantic::identity::DeclarationId,
        class: crate::heap::ClassId,
    ) -> PhResult<()> {
        if recipe.sealed && !recipe.is_base {
            return Err(internal(format!("primordial class {} is sealed but not a base class", declaration_id.name)));
        }
        let metaclass = self.vm.heap.class(class).class;
        {
            let runtime = self.vm.heap.class_mut(class);
            runtime.is_abstract = recipe.is_abstract;
            runtime.is_base = recipe.is_base;
        }
        {
            let runtime = self.vm.heap.class_mut(metaclass);
            runtime.is_abstract = false;
            runtime.is_base = recipe.is_base;
        }
        if recipe.sealed
            && let Some(module) = self.vm.module_registry.get(&declaration_id.module).map(|entry| entry.object)
        {
            let key = ClassKey {
                module,
                name: self.vm.interner.intern(&declaration_id.name),
            };
            self.vm.sealed_classes.insert(key, module);
        }
        Ok(())
    }

    fn preallocate_source_classes(&mut self) -> PhResult<()> {
        use std::collections::BTreeSet;

        let declarations = self
            .image
            .classes
            .iter()
            .filter(|recipe| recipe.class.side == StableDispatchSide::Instance && matches!(&recipe.allocation, PortableClassAllocationV1::SourceDeclared))
            .map(|recipe| recipe.class.declaration.clone())
            .collect::<Vec<_>>();
        let mut active = BTreeSet::new();
        for declaration in declarations {
            self.preallocate_source_class(&declaration, &mut active)?;
        }
        Ok(())
    }

    fn preallocate_source_class(
        &mut self,
        declaration: &telos_type_meta::identity::StableDeclarationRef,
        active: &mut std::collections::BTreeSet<telos_type_meta::identity::StableDeclarationRef>,
    ) -> PhResult<crate::heap::ClassId> {
        if let Some(class) = self.vm.typing_registry.resolve_nominal(declaration) {
            return Ok(class);
        }
        if !active.insert(declaration.clone()) {
            return Err(internal(format!("artifact source class preallocation cycle at {declaration:?}")));
        }

        let recipe = self
            .image
            .classes
            .iter()
            .find(|recipe| {
                recipe.class.declaration == *declaration
                    && recipe.class.side == StableDispatchSide::Instance
                    && matches!(&recipe.allocation, PortableClassAllocationV1::SourceDeclared)
            })
            .cloned()
            .ok_or_else(|| internal(format!("artifact source class recipe {declaration:?} is absent")))?;

        let declaration_id = telos_semantic::metadata::stable_identity::from_stable_declaration(declaration).map_err(internal)?;
        let module = self
            .vm
            .module_registry
            .get(&declaration_id.module)
            .ok_or_else(|| internal(format!("artifact class owner module {} is absent", declaration_id.module)))?
            .object;
        let superclass = recipe
            .superclass
            .as_ref()
            .map(|superclass| self.preallocate_class_reference(superclass, active))
            .transpose()?;

        let name = declaration_id.name.to_string();
        let class = self.vm.preallocate_artifact_class(module, &name, superclass)?;
        {
            let runtime = self.vm.heap.class_mut(class);
            runtime.native_repr = recipe.native_repr;
            runtime.is_abstract = recipe.is_abstract;
            runtime.is_base = recipe.is_base;
        }

        let key = ClassKey {
            module,
            name: self.vm.interner.intern(&name),
        };
        if recipe.sealed {
            self.vm.sealed_classes.insert(key, module);
        }
        if let (Some(parent), Some(parent_class)) = (recipe.superclass.as_ref(), superclass)
            && parent_class != self.vm.universe.classes.object_class
        {
            let parent_id = telos_semantic::metadata::stable_identity::from_stable_declaration(&parent.declaration).map_err(internal)?;
            let parent_module = self
                .vm
                .module_registry
                .get(&parent_id.module)
                .ok_or_else(|| internal(format!("artifact superclass owner module {} is absent", parent_id.module)))?
                .object;
            let parent_key = ClassKey {
                module: parent_module,
                name: self.vm.interner.intern(&parent_id.name),
            };
            self.vm.class_parents.insert(key, parent_key);
        }

        active.remove(declaration);
        Ok(class)
    }

    fn preallocate_class_reference(
        &mut self,
        reference: &StableClassRefV1,
        active: &mut std::collections::BTreeSet<telos_type_meta::identity::StableDeclarationRef>,
    ) -> PhResult<crate::heap::ClassId> {
        let base = match self.vm.typing_registry.resolve_nominal(&reference.declaration) {
            Some(class) => class,
            None => self.preallocate_source_class(&reference.declaration, active)?,
        };
        Ok(match reference.side {
            StableDispatchSide::Instance => base,
            StableDispatchSide::Class => self.vm.heap.class(base).class,
        })
    }

    fn materialize_closure(
        &mut self,
        prototype: PrototypeId,
        module: crate::heap::ObjRef,
        lexical_class: Option<crate::heap::ClassId>,
        super_anchor: Option<crate::heap::ClassId>,
    ) -> PhResult<crate::heap::ObjRef> {
        let needs_intrinsic_context = self
            .image
            .prototypes
            .get(prototype.0 as usize)
            .ok_or_else(|| internal(format!("artifact prototype {} is absent", prototype.0)))?
            .needs_intrinsic_context;
        let callable = self.materialize_callable(prototype, module)?;
        let bilateral_capture = match &self.image.prototypes[prototype.0 as usize].owner {
            PrototypeOwnerV1::Callable { callable: owner } if crate::vm::retained_bilateral::is_order_factory(owner) => {
                Some(crate::vm::retained_bilateral::order_factory(&self.vm.heap, &callable, owner.clone()).map_err(internal)?)
            }
            _ => None,
        };
        Ok(self.vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class,
            super_anchor,
            foreign_receiver_guard: None,
            needs_intrinsic_context,
            intrinsic_context: None,
            bilateral_capture,
        }))))
    }

    fn materialize_callable(&mut self, id: PrototypeId, module: crate::heap::ObjRef) -> PhResult<Rc<Callable>> {
        let index = id.0 as usize;
        if let Some(callable) = self.callables.get(index).and_then(Clone::clone) {
            return Ok(callable);
        }
        let row = self
            .image
            .prototypes
            .get(index)
            .cloned()
            .ok_or_else(|| internal(format!("artifact prototype {} is absent", id.0)))?;
        let mut chunk = Chunk::new();
        chunk.tuple_lexical_block = matches!(row.owner, telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Nested { .. });
        for constant in row.constants.iter().copied() {
            chunk.constants.push(self.materialize_constant(constant)?);
        }
        let semantic_pool = self
            .image
            .semantic_pools
            .get(row.semantics.0 as usize)
            .ok_or_else(|| internal(format!("artifact semantic pool {} is absent", row.semantics.0)))?;
        let (executable_semantics, type_test_surfaces, variant_constructions) =
            super::semantic_materialize::materialize_semantic_pool(self.vm, semantic_pool, &row.constants, &self.image.native_anchors)?;
        chunk.executable_semantics = executable_semantics;
        chunk.type_test_surfaces = type_test_surfaces;
        if !row.case_trait_sites.is_empty() || !row.case_provenance_anchors.is_empty() {
            let telos_compiler_artifact::executable::prototype::PrototypeOwnerV1::Callable { callable } = &row.owner else {
                return Err(internal(format!("artifact prototype {} case metadata has no callable owner", id.0)));
            };
            chunk.portable_case_trait_sites = row.case_trait_sites.clone();
            chunk.portable_case_provenance_anchors = row.case_provenance_anchors.clone();
            chunk.portable_case_metadata_owner = Some(callable.clone());
        }
        if row
            .code
            .iter()
            .any(|op| matches!(op, telos_compiler_artifact::executable::instruction::PortableInstructionV1::GetTupleSlot { .. }))
        {
            let (_, callable) = super::tuple_body_owner(self.image, index).ok_or_else(|| internal("missing projection body"))?;
            chunk.tuple_projection_owner = Some(std::sync::Arc::new(callable.clone()));
        }
        for site in &row.variant_constructions {
            let spec = variant_constructions.get(site.construction as usize).cloned().ok_or_else(|| {
                internal(format!(
                    "artifact prototype {} variant-construction row references absent construction {}",
                    id.0, site.construction
                ))
            })?;
            chunk.register_variant_construction_at(site.instruction as usize, spec);
        }
        for site in &row.resolved_call_environments {
            let environment = u16::try_from(site.environment)
                .ok()
                .filter(|environment| usize::from(*environment) < chunk.executable_semantics.call_environment_recipes.len())
                .ok_or_else(|| {
                    internal(format!(
                        "artifact prototype {} resolved call-environment row references absent environment {}",
                        id.0, site.environment
                    ))
                })?;
            chunk.register_resolved_call_environment_at(site.instruction as usize, environment);
        }
        // Schema 10 persists the proven and checked rows of every send, so
        // the rows are authoritative: a send that reaches interception
        // without one fails closed instead of being trusted as proven.
        chunk.send_sites_recorded = self.image.compatibility.executable_schema >= telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V10;
        for site in &row.send_sites {
            let read_exact_recipe = |idx: Option<u32>, label: &str| -> PhResult<Option<crate::typing::RuntimeTypeRecipe>> {
                idx.map(|i| {
                    chunk
                        .executable_semantics
                        .exact_value_types
                        .get(i as usize)
                        .copied()
                        .ok_or_else(|| internal(format!("artifact prototype {} references absent {label} {i}", id.0)))
                })
                .transpose()
            };
            let caller_surface = read_exact_recipe(site.caller_surface, "caller surface")?;
            let send_site = match site.kind {
                telos_compiler_artifact::executable::prototype::PortableSendSiteKindV1::Proven => {
                    let proven_arguments = read_exact_recipe(site.proven_arguments, "proven arguments")?;
                    let proven_result = read_exact_recipe(site.proven_result, "proven result")?;
                    let caller_contract = match (proven_arguments, proven_result) {
                        (Some(arguments), Some(result)) => {
                            let tuple_at = if let Some(at) = site.tuple_at.as_ref() {
                                use crate::primitive::tuple::TupleCheckedKeyRecipe;
                                use crate::typing::RuntimeTypeRecipe;
                                use telos_compiler_artifact::executable::prototype::PortableTupleOperationV1;
                                // Admission proved the recipe mode and canonical root.
                                // Preserve templates until the caller environment is available.
                                let reified =
                                    |index, label| read_exact_recipe(Some(index), label)?.ok_or_else(|| internal("missing admitted Tuple result recipe"));
                                let (operation, key, legacy_literal_bits) = match at.operation {
                                    PortableTupleOperationV1::SafeIntegerLookup => {
                                        let (key, bits) = match reified(at.key, "Tuple at key")? {
                                            RuntimeTypeRecipe::Closed(term) => (TupleCheckedKeyRecipe::Integer(term), Some(at.literal_bits)),
                                            RuntimeTypeRecipe::Template(term) => (TupleCheckedKeyRecipe::Integer(term), None),
                                        };
                                        (crate::primitive::tuple::TupleCheckedOperation::SafeInteger, key, bits)
                                    }
                                    PortableTupleOperationV1::RaisingIntegerLookup => {
                                        let (key, bits) = match reified(at.key, "Tuple subscript key")? {
                                            RuntimeTypeRecipe::Closed(term) => (TupleCheckedKeyRecipe::Integer(term), Some(at.literal_bits)),
                                            RuntimeTypeRecipe::Template(term) => (TupleCheckedKeyRecipe::Integer(term), None),
                                        };
                                        (crate::primitive::tuple::TupleCheckedOperation::RaisingInteger, key, bits)
                                    }
                                    PortableTupleOperationV1::SafeSymbolLookup => (
                                        crate::primitive::tuple::TupleCheckedOperation::SafeSymbol,
                                        TupleCheckedKeyRecipe::Symbol(std::sync::Arc::from(
                                            at.key_symbol.clone().ok_or_else(|| internal("missing admitted Tuple Symbol key"))?,
                                        )),
                                        None,
                                    ),
                                    PortableTupleOperationV1::RaisingSymbolLookup => (
                                        crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol,
                                        TupleCheckedKeyRecipe::Symbol(std::sync::Arc::from(
                                            at.key_symbol.clone().ok_or_else(|| internal("missing admitted Tuple Symbol key"))?,
                                        )),
                                        None,
                                    ),
                                    PortableTupleOperationV1::RangeSlice => {
                                        let key_range = at.key_range.ok_or_else(|| internal("missing admitted Tuple Range key"))?;
                                        let lower = match key_range.lower {
                                            Some(index) => match reified(index, "Tuple slice lower")? {
                                                RuntimeTypeRecipe::Closed(term) => Some(term),
                                                RuntimeTypeRecipe::Template(_) => {
                                                    return Err(internal("admitted Tuple slice lower is not closed"));
                                                }
                                            },
                                            None => None,
                                        };
                                        let upper = match key_range.upper {
                                            Some(index) => match reified(index, "Tuple slice upper")? {
                                                RuntimeTypeRecipe::Closed(term) => Some(term),
                                                RuntimeTypeRecipe::Template(_) => {
                                                    return Err(internal("admitted Tuple slice upper is not closed"));
                                                }
                                            },
                                            None => None,
                                        };
                                        (
                                            crate::primitive::tuple::TupleCheckedOperation::RangeSlice,
                                            TupleCheckedKeyRecipe::Range {
                                                lower,
                                                upper,
                                                upper_inclusive: key_range.upper_inclusive,
                                            },
                                            None,
                                        )
                                    }
                                };
                                let (_, callable) = super::tuple_body_owner(self.image, index).ok_or_else(|| internal("missing Tuple operation body"))?;
                                Some(crate::chunk::TupleAtLiteralSiteSpec {
                                    owner: std::sync::Arc::new(callable.clone()),
                                    mandatory: true, // admitted descriptors are never discarded
                                    expression: at.expression,
                                    receiver_slot: at.receiver_slot,
                                    operation,
                                    legacy_literal_bits,
                                    recipes: std::sync::Arc::new(crate::primitive::tuple::TupleAtCheckedResultRecipes {
                                        receiver: reified(at.receiver, "Tuple operation receiver")?,
                                        key,
                                        payload: reified(at.payload, "Tuple operation payload")?,
                                        result: reified(at.result, "Tuple operation result")?,
                                    }),
                                })
                            } else {
                                None
                            };
                            Some(crate::chunk::ProvenCallSiteSpec { arguments, result, tuple_at })
                        }
                        (None, None) => None,
                        _ => {
                            return Err(internal(format!("artifact prototype {} has partial proven send-site contract", id.0)));
                        }
                    };
                    crate::chunk::ExecutableSendSite::Proven {
                        caller_surface,
                        caller_contract,
                        actual_scalar_candidate: site
                            .actual_scalar_arguments
                            .as_ref()
                            .map(|row| -> PhResult<_> {
                                let contributions = row
                                    .contributions
                                    .iter()
                                    .map(|slot| {
                                        Ok(crate::chunk::ActualScalarSlotCandidate {
                                            producer: slot.producer,
                                            label: slot.label.as_deref().map(Box::from),
                                            recipe: read_exact_recipe(slot.recipe, "actual scalar argument")?,
                                        })
                                    })
                                    .collect::<PhResult<Box<[_]>>>()?;
                                Ok(std::sync::Arc::new(crate::chunk::ActualScalarSiteCandidate {
                                    expression: row.expression,
                                    contributions,
                                }))
                            })
                            .transpose()?,
                    }
                }
                telos_compiler_artifact::executable::prototype::PortableSendSiteKindV1::Checked { construction } => {
                    let caller_contract = chunk
                        .executable_semantics
                        .data_constructions
                        .get(construction as usize)
                        .cloned()
                        .ok_or_else(|| {
                            internal(format!(
                                "artifact prototype {} send-site contract references absent data construction {construction}",
                                id.0
                            ))
                        })?;
                    let caller_contract = crate::chunk::CheckedCallSiteSpec::from_relocated_message(
                        caller_contract,
                        &self.vm.typing_registry,
                        &self.vm.runtime_typing_context.overlay,
                    )
                    .map_err(|error| internal(format!("artifact prototype {} send-site contract: {error}", id.0)))?;
                    crate::chunk::ExecutableSendSite::Checked {
                        caller_contract: std::sync::Arc::new(caller_contract),
                        caller_surface,
                    }
                }
            };
            chunk.register_send_site_at(site.instruction as usize, send_site);
        }
        if !row.proxy_creation_sites.is_empty() {
            let mut materialized_specs: Vec<Option<Arc<crate::chunk::ExecutableProxyCreationSpec>>> = vec![None; semantic_pool.proxy_creation_specs.len()];
            for site in &row.proxy_creation_sites {
                let spec_index = site.spec as usize;
                let spec = if let Some(cached) = materialized_specs.get(spec_index).and_then(Option::as_ref) {
                    Arc::clone(cached)
                } else {
                    let portable_spec = semantic_pool
                        .proxy_creation_specs
                        .get(spec_index)
                        .ok_or_else(|| internal(format!("artifact prototype {} proxy-creation site references absent spec {}", id.0, site.spec)))?;
                    let handler = portable_spec
                        .handler
                        .as_ref()
                        .map(|handler| match handler {
                            telos_compiler_artifact::executable::semantic::PortableProxyCreationHandlerV1::ExactAt {
                                kind,
                                wrapper,
                                evidence_slot,
                                handler_invocation,
                                site_parameter,
                                arm_parameter,
                                live,
                            } => {
                                if (*handler_invocation as usize) >= chunk.executable_semantics.runtime_trait_invocations.len() {
                                    return Err(internal(format!(
                                        "artifact prototype {} proxy-creation handler trait invocation {} is out of bounds",
                                        id.0, handler_invocation
                                    )));
                                }
                                Ok(crate::chunk::ExecutableProxyCreationHandler::Exact {
                                    kind: interception_handler_kind(kind),
                                    coordinate: crate::modules::semantic_lowering::ProxyHandlerEvidenceCoordinate {
                                        wrapper: wrapper.clone(),
                                        slot: *evidence_slot,
                                    },
                                    handler_invocation_slot: *handler_invocation,
                                    site_parameter: super::semantic_materialize::type_parameter(site_parameter)?,
                                    arm_parameter: super::semantic_materialize::type_parameter(arm_parameter)?,
                                    live: super::semantic_materialize::interception_handler_live(live)?,
                                })
                            }
                            telos_compiler_artifact::executable::semantic::PortableProxyCreationHandlerV1::ForwardedAt { kind, wrapper, evidence_slot } => {
                                Ok(crate::chunk::ExecutableProxyCreationHandler::Forwarded {
                                    kind: interception_handler_kind(kind),
                                    coordinate: crate::modules::semantic_lowering::ProxyHandlerEvidenceCoordinate {
                                        wrapper: wrapper.clone(),
                                        slot: *evidence_slot,
                                    },
                                })
                            }
                            _ => Err(internal("legacy proxy creation has no certified handler evidence coordinate")),
                        })
                        .transpose()?;
                    let transform = portable_spec
                        .transform
                        .as_ref()
                        .map(|recipe| super::semantic_materialize::materialize_runtime_type_recipe(self.vm, semantic_pool, &row.constants, recipe))
                        .transpose()?;
                    use telos_compiler_artifact::executable::semantic::PortableProxyDeliveryV1;
                    let spec = Arc::new(crate::chunk::ExecutableProxyCreationSpec {
                        final_route: match &portable_spec.delivery {
                            PortableProxyDeliveryV1::FinalRoute { callable } => {
                                Some(telos_semantic::metadata::stable_identity::from_stable_callable(callable).map_err(internal)?)
                            }
                            _ => None,
                        },
                        selectors: portable_spec
                            .selectors
                            .as_ref()
                            .map(|selectors| selectors.iter().map(|s| s.clone().into_boxed_str()).collect()),
                        handler,
                        transform,
                        argument_map_identity: matches!(portable_spec.delivery, PortableProxyDeliveryV1::IdentityArgumentMap),
                    });
                    materialized_specs[spec_index] = Some(Arc::clone(&spec));
                    spec
                };
                chunk.register_proxy_creation_site_at(site.instruction as usize, spec);
            }
        }
        if !row.family_restriction_sites.is_empty() {
            let mut materialized_specs: Vec<Option<Arc<crate::chunk::ExecutableFamilyRestrictionSpec>>> =
                vec![None; semantic_pool.family_restriction_specs.len()];
            for site in &row.family_restriction_sites {
                let spec_index = site.spec as usize;
                let spec = if let Some(cached) = materialized_specs.get(spec_index).and_then(Option::as_ref) {
                    Arc::clone(cached)
                } else {
                    let portable_spec = semantic_pool.family_restriction_specs.get(spec_index).ok_or_else(|| {
                        internal(format!(
                            "artifact prototype {} Family restriction site references absent spec {}",
                            id.0, site.spec
                        ))
                    })?;
                    let mut domains = Vec::with_capacity(portable_spec.domains.len());
                    for domain in &portable_spec.domains {
                        let selector = telos_common::selector::Selector::try_decode_exact(&domain.fixed).map_err(|error| {
                            internal(format!(
                                "artifact prototype {} Family restriction selector `{}` is invalid: {error}",
                                id.0, domain.fixed
                            ))
                        })?;
                        let domain = if domain.positional_rest || domain.labeled_rest {
                            if selector.kind != telos_common::selector::SelectorKind::Method {
                                return Err(internal(format!(
                                    "artifact prototype {} Family restriction rest domain is not a method selector",
                                    id.0
                                )));
                            }
                            telos_common::selector::SelectorDomain::with_rest(selector, domain.positional_rest, domain.labeled_rest)
                        } else {
                            telos_common::selector::SelectorDomain::exact(selector)
                        };
                        domains.push(domain);
                    }
                    let scope_type = portable_spec
                        .scope_type
                        .as_ref()
                        .map(|recipe| super::semantic_materialize::materialize_runtime_type_recipe(self.vm, semantic_pool, &row.constants, recipe))
                        .transpose()?;
                    let result_type =
                        super::semantic_materialize::materialize_runtime_type_recipe(self.vm, semantic_pool, &row.constants, &portable_spec.result_type)?;
                    let spec = Arc::new(crate::chunk::ExecutableFamilyRestrictionSpec {
                        scope: telos_common::selector::SelectorScope::new(domains),
                        scope_type,
                        result_type,
                    });
                    materialized_specs[spec_index] = Some(Arc::clone(&spec));
                    spec
                };
                chunk.register_family_restriction_site_at(site.instruction as usize, spec);
            }
        }
        for (index, instruction) in row.code.into_iter().enumerate() {
            let span = row.spans.get(index).map_or_else(SourceRange::default, |span| {
                SourceRange::new(
                    usize::try_from(span.start).unwrap_or(usize::MAX),
                    usize::try_from(span.end).unwrap_or(usize::MAX),
                )
            });
            let opcode = Bytecode::from_portable_instruction(instruction, &mut chunk.executable_semantics, span)
                .map_err(|error| internal(format!("artifact prototype {} instruction {index}: {error}", id.0)))?;
            chunk.add_instruction(opcode, span);
        }
        for anchor in &row.case_provenance_anchors {
            if let telos_compiler_artifact::executable::prototype::PortableCaseAnchorKindV1::CheckedCall { case_local, variant, .. } = anchor.kind {
                if usize::from(variant) >= chunk.executable_semantics.variant_targets.len() {
                    return Err(internal(format!(
                        "artifact prototype {} checked-call anchor references absent variant target {variant}",
                        id.0
                    )));
                }
                chunk
                    .register_case_checked_call_context_at(anchor.instruction as usize, crate::chunk::CaseCheckedCallContext { case_local, variant })
                    .map_err(|error| internal(format!("artifact prototype {} invalid checked-call context: {error}", id.0)))?;
            }
        }
        if self.vm.heap.module(module).sources.is_empty() {
            self.vm.heap.module_mut(module).push_source(Arc::new(String::new()));
        }
        chunk.source_id = 0;
        chunk.prepare_invoke_sites(&mut self.vm.interner)?;
        chunk.materialize_runtime_intrinsics()?;
        let parameter_shape = ParameterShape {
            fixed_positionals: row.parameters.fixed_positionals as usize,
            fixed_labels: row.parameters.fixed_labels.iter().map(|label| self.vm.interner.intern(label)).collect(),
            rest: row.parameters.rest.map(|rest| match rest {
                RestKindV1::Positional => RestKind::Positional,
                RestKindV1::Labeled => RestKind::Labeled,
                RestKindV1::Split => RestKind::Split,
                RestKindV1::Complete => RestKind::Complete,
            }),
        };
        let entry_slots = match row.owner {
            PrototypeOwnerV1::ModuleInitializer { .. } => 0,
            PrototypeOwnerV1::Callable { .. } | PrototypeOwnerV1::Nested { .. } => parameter_shape.callable_entry_slots(),
        };
        // opt.proof.guaranteed-representation-proofs (slice b): checked-entry zero-guards require portable entry-slot domain
        // evidence; pass `&[]` until that certificate exists.
        chunk.materialize_runtime_intrinsic_entry_guards(entry_slots, &[]);
        let callable = Rc::new(Callable {
            chunk,
            max_slots: row.max_slots as usize,
            num_upvalues: row.upvalues.len(),
            upvalues: row
                .upvalues
                .into_iter()
                .map(|capture| match capture {
                    UpvalueCaptureV1::Local(index) => UpvalueDescriptor {
                        is_local: true,
                        index: index as usize,
                    },
                    UpvalueCaptureV1::Upvalue(index) => UpvalueDescriptor {
                        is_local: false,
                        index: index as usize,
                    },
                })
                .collect(),
            arity: row.arity as usize,
            parameter_shape,
            name_sym: self.vm.interner.intern(&row.name),
            local_names: row.local_names.iter().map(|name| self.vm.interner.intern(name)).collect(),
        });
        self.callables[index] = Some(Rc::clone(&callable));
        Ok(callable)
    }

    fn materialize_constant(&mut self, id: ConstantId) -> PhResult<Value> {
        let index = id.0 as usize;
        if let Some(value) = self.constants.get(index).and_then(|value| *value) {
            return Ok(value);
        }
        let recipe = self
            .image
            .constants
            .get(index)
            .cloned()
            .ok_or_else(|| internal(format!("artifact constant {} is absent", id.0)))?;
        let value = match recipe {
            ConstantRecipeV1::None => Value::none(),
            ConstantRecipeV1::Unit => Value::unit(),
            ConstantRecipeV1::EmptyRecord => Value::empty_record(),
            ConstantRecipeV1::EmptyPack => Value::empty_pack(),
            ConstantRecipeV1::Boolean { value } => Value::bool(value),
            ConstantRecipeV1::Integer { bits } => Value::int(i64::from_le_bytes(bits.to_le_bytes())),
            ConstantRecipeV1::Float { bits } => Value::float(f64::from_bits(bits)),
            ConstantRecipeV1::Character { scalar } => Value::char(char::from_u32(scalar).ok_or_else(|| internal("invalid artifact character"))?),
            ConstantRecipeV1::Symbol { text } => Value::symbol(self.vm.interner.intern(&text)),
            ConstantRecipeV1::String { text } => self.vm.alloc_string_value(text),
            ConstantRecipeV1::BigInteger { negative, magnitude } => {
                let sign = if negative { num_bigint::Sign::Minus } else { num_bigint::Sign::Plus };
                normalize_bigint(num_bigint::BigInt::from_bytes_le(sign, &magnitude), &mut self.vm.heap)
            }
            ConstantRecipeV1::Class { reference } => Value::obj(self.resolve_class(&reference)?),
            ConstantRecipeV1::Module { module } => {
                let id = telos_semantic::metadata::stable_identity::from_stable_module(&module).map_err(internal)?;
                Value::obj(
                    self.vm
                        .module_registry
                        .get(&id)
                        .ok_or_else(|| internal(format!("artifact module {id} is absent")))?
                        .object,
                )
            }
            ConstantRecipeV1::ClosureTemplate {
                prototype,
                module,
                lexical_class,
                super_anchor,
            } => {
                let module_id = telos_semantic::metadata::stable_identity::from_stable_module(&module).map_err(internal)?;
                let module = self
                    .vm
                    .module_registry
                    .get(&module_id)
                    .ok_or_else(|| internal(format!("artifact module {module_id} is absent")))?
                    .object;
                let lexical_class = lexical_class.as_ref().map(|class| self.resolve_class(class)).transpose()?;
                let super_anchor = super_anchor.as_ref().map(|class| self.resolve_class(class)).transpose()?;
                Value::obj(self.materialize_closure(prototype, module, lexical_class, super_anchor)?)
            }
            ConstantRecipeV1::Method { recipe } => {
                let method = match self.executable.route_arm(id.0).cloned() {
                    Some(arm) => self.materialize_route_arm_method(recipe, &arm)?,
                    None => self.materialize_method(recipe)?,
                };
                if let Some(plan) = self.attribute_chains_by_constant.get(&id.0).cloned() {
                    self.vm.heap.method_mut(method).attribute_chain = Some(crate::method::MethodAttributeChain::Pending(plan));
                }
                Value::obj(method)
            }
            ConstantRecipeV1::DetachedMethodRef { callable } => {
                Value::obj(resolve_detached_method(self.vm, &callable).map_err(|error| internal(error.to_string()))?)
            }
            ConstantRecipeV1::SelectorPattern { pattern } => Value::obj(self.vm.alloc_selector_pattern(portable_selector_pattern(pattern)?)),
            ConstantRecipeV1::Vector { elements } => {
                let values = elements.into_iter().map(|id| self.materialize_constant(id)).collect::<PhResult<Vec<_>>>()?;
                Value::obj(self.vm.heap.alloc_vector(values))
            }
            ConstantRecipeV1::FrozenArray { elements } => {
                let values = elements.into_iter().map(|id| self.materialize_constant(id)).collect::<PhResult<Vec<_>>>()?;
                Value::obj(self.vm.heap.alloc(Object::Array(crate::heap::ArrayObject::from_vec_frozen(values))))
            }
            ConstantRecipeV1::Tuple {
                positionals,
                labels,
                labeled_values,
            } => {
                let positionals = positionals.into_iter().map(|id| self.materialize_constant(id)).collect::<PhResult<Vec<_>>>()?;
                let labeled_values = labeled_values
                    .into_iter()
                    .map(|id| self.materialize_constant(id))
                    .collect::<PhResult<Vec<_>>>()?;
                let labeled = labels
                    .into_iter()
                    .zip(labeled_values)
                    .map(|(label, value)| (self.vm.interner.intern(&label), value))
                    .collect();
                crate::product::finish_tuple_value(self.vm, positionals, labeled)?
            }
            ConstantRecipeV1::Record { labels, values } => {
                let values = values.into_iter().map(|id| self.materialize_constant(id)).collect::<PhResult<Vec<_>>>()?;
                crate::product::finish_record(
                    self.vm,
                    labels
                        .into_iter()
                        .zip(values)
                        .map(|(label, value)| (telos_semantic::FieldKey::string(label), value))
                        .collect(),
                )
                .map_err(|error| internal(format!("artifact record constant is invalid: {error:?}")))?
            }
            ConstantRecipeV1::Pack {
                positionals,
                labels,
                labeled_values,
            } => {
                let positionals = positionals.into_iter().map(|id| self.materialize_constant(id)).collect::<PhResult<Vec<_>>>()?;
                let labeled_values = labeled_values
                    .into_iter()
                    .map(|id| self.materialize_constant(id))
                    .collect::<PhResult<Vec<_>>>()?;
                let labeled = labels
                    .into_iter()
                    .zip(labeled_values)
                    .map(|(label, value)| (self.vm.interner.intern(&label), value))
                    .collect();
                crate::product::finish_pack_value(self.vm, positionals, labeled)?
            }
            ConstantRecipeV1::Nil => Value::nil(),
        };
        self.constants[index] = Some(value);
        Ok(value)
    }

    fn resolve_class(&self, reference: &StableClassRefV1) -> PhResult<crate::heap::ClassId> {
        let class = self
            .vm
            .typing_registry
            .resolve_nominal(&reference.declaration)
            .ok_or_else(|| internal(format!("artifact class {:?} is not materialized", reference.declaration)))?;
        Ok(match reference.side {
            StableDispatchSide::Instance => class,
            StableDispatchSide::Class => self.vm.heap.class(class).class,
        })
    }

    /// Materializes the method of one validator-certified typed route arm and
    /// seeds its arm state with the certified diagnostic product, which the
    /// initializer's `RouteArm` instruction then retains.
    ///
    /// A native arm gets its own method object for its exact typed primitive;
    /// the selector-level installed method belongs to no single arm.
    fn materialize_route_arm_method(&mut self, recipe: MethodRecipeV1, arm: &super::validate::CertifiedRouteArmRef) -> PhResult<crate::heap::ObjRef> {
        let method = match recipe.body {
            MethodBodyV1::Native { anchor } => {
                let anchor = self
                    .image
                    .native_anchors
                    .get(anchor.0 as usize)
                    .ok_or_else(|| internal("artifact native anchor is absent"))?;
                let key = crate::native::registry::PRIMITIVES
                    .iter()
                    .map(|desc| desc.surface.key)
                    .find(|key| key.is_typed_arm() && crate::native::primitive_binding_key(*key) == anchor.binding_key)
                    .ok_or_else(|| internal(format!("typed route arm native anchor {} is not a typed primitive arm", anchor.binding_key)))?;
                crate::native::install::typed_arm_method(self.vm, key)?
            }
            MethodBodyV1::Closure { .. } | MethodBodyV1::InheritedAlias { .. } | MethodBodyV1::AttributeProvided => self.materialize_method(recipe)?,
        };
        let spec = self.certified_route_arm_lowering(arm)?;
        let metadata_ref = self
            .vm
            .typing_registry
            .lookup_callable_metadata(&arm.callable)
            .ok_or_else(|| internal(format!("certified typed route arm metadata is missing for {:?}", arm.callable)))?;
        let runtime_callable = crate::typing::side_table::RuntimeCallableRef {
            pool: metadata_ref.pool,
            record: metadata_ref.record,
        };
        self.vm
            .typing_registry
            .method_semantics
            .insert_if_consistent(method, runtime_callable)
            .map_err(|existing| {
                internal(format!(
                    "certified typed route arm method {method:?} already has conflicting callable metadata {existing:?}; requested {runtime_callable:?}"
                ))
            })?;
        let expected_slots = u16::try_from(spec.slots.len()).map_err(|_| internal("typed route arm has too many discriminating slots"))?;
        self.vm.heap.method_mut(method).route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: spec.rank,
            arm_count: spec.arm_count,
            expected_slots,
            slots: Vec::new(),
            expected: Some(spec.expected),
        })));
        Ok(method)
    }

    /// The runtime lowering the owner module projected for one certified
    /// route arm, matched by route entry and canonical rank.
    fn certified_route_arm_lowering(&self, arm: &super::validate::CertifiedRouteArmRef) -> PhResult<crate::modules::semantic_lowering::RouteArmLoweringSpec> {
        let entry_callable = telos_semantic::metadata::stable_identity::from_stable_callable(&arm.entry).map_err(internal)?;
        let entry = entry_callable.entry();
        let module = self
            .vm
            .module_registry
            .get(entry.module())
            .ok_or_else(|| internal(format!("typed route arm module {} is not materialized", entry.module())))?
            .object;
        self.vm
            .heap
            .module(module)
            .lowering
            .as_ref()
            .and_then(|lowering| {
                lowering
                    .effective_route_arms
                    .iter()
                    .find(|((receiver, callable), spec)| {
                        Some(receiver) == entry_callable.try_declaration_owner()
                            && callable.side == entry_callable.side
                            && callable.selector == entry_callable.selector
                            && spec.rank == arm.rank
                    })
                    .map(|(_, spec)| spec.clone())
                    .or_else(|| {
                        lowering
                            .route_arms
                            .iter()
                            .find(|(callable, spec)| callable.entry() == entry && spec.rank == arm.rank)
                            .map(|(_, spec)| spec.clone())
                    })
            })
            .ok_or_else(|| internal(format!("typed route arm {} of {entry:?} has no certified lowering", arm.rank)))
    }

    fn materialize_method(&mut self, recipe: MethodRecipeV1) -> PhResult<crate::heap::ObjRef> {
        let MethodRecipeV1 {
            signature: recipe_signature,
            body,
            visibility,
            holder,
            access_owner,
            origin,
            contracts,
            attributes,
            attributes_frozen,
        } = recipe;
        match body {
            MethodBodyV1::Native { anchor } => {
                let anchor = self
                    .image
                    .native_anchors
                    .get(anchor.0 as usize)
                    .ok_or_else(|| internal("artifact native anchor is absent"))?
                    .clone();
                let selector = self.vm.interner.intern(&anchor.signature.selector);
                if let Some(descriptor) = crate::native::TRAIT_DEFAULT_PRIMITIVES
                    .iter()
                    .find(|descriptor| crate::native::trait_default_binding_key(descriptor.key) == anchor.binding_key)
                {
                    let module = self.resolve_module(&anchor.owner.declaration.module)?;
                    return Ok(crate::native::install_trait_default(self.vm, descriptor, module));
                }
                if matches!(anchor.owner.declaration.path.as_ref(), [segment] if segment.as_ref() == "<module-behavior>")
                    && anchor.owner.side == StableDispatchSide::Instance
                {
                    let module_id = telos_semantic::metadata::stable_identity::from_stable_module(&anchor.owner.declaration.module).map_err(internal)?;
                    let module_ref = self.resolve_module(&anchor.owner.declaration.module)?;
                    let holder = self.vm.ensure_module_behavior_class(module_ref);
                    let descriptor = crate::native::registry::module_function_primitive(&module_id, &anchor.signature.selector)
                        .ok_or_else(|| internal(format!("registered native module function {} is absent", anchor.binding_key)))?;
                    if let Some(existing) = self.vm.heap.class(holder).get_method(selector)
                        && crate::native::install::module_function_method_matches(self.vm, existing, descriptor.key, holder, selector)
                    {
                        return Ok(existing);
                    }
                    let sig = signature(self.vm, recipe_signature);
                    let mut method = match descriptor.entry {
                        crate::native::PrimitiveEntry::Value(function) => MethodObject::new_primitive(sig, function, holder),
                        crate::native::PrimitiveEntry::Shape(function) => MethodObject::new_shape_primitive(selector, sig, function, holder),
                    };
                    self.apply_method_recipe_metadata(&mut method, visibility, access_owner, origin, contracts, attributes, attributes_frozen)?;
                    let method_obj = self.vm.heap.alloc(Object::Method(Box::new(method)));
                    let abi = match descriptor.entry {
                        crate::native::PrimitiveEntry::Value(_) => telos_native_meta::PrimitiveAbi::Value,
                        crate::native::PrimitiveEntry::Shape(_) => telos_native_meta::PrimitiveAbi::Shape,
                    };
                    self.vm.typing_registry.method_implementations.insert(
                        method_obj,
                        crate::typing::side_table::RuntimeImplementationRef {
                            kind: telos_native_meta::ImplementationProvenance::NativePrimitive,
                            key: None,
                            module_function: Some(descriptor.key),
                            trait_default: None,
                            intrinsic: None,
                            abi: Some(abi),
                            source: Some(descriptor.source),
                        },
                    );
                    Ok(method_obj)
                } else {
                    let owner = self.resolve_class(&anchor.owner)?;
                    self.vm
                        .heap
                        .class(owner)
                        .get_method(selector)
                        .ok_or_else(|| internal(format!("installed native method {} is absent", anchor.binding_key)))
                }
            }
            MethodBodyV1::Closure { template } => {
                let closure = self
                    .materialize_constant(template)?
                    .as_obj()
                    .ok_or_else(|| internal("artifact method template is not an object"))?;
                let holder = holder.as_ref().map(|class| self.resolve_class(class)).transpose()?;
                let mut method = MethodObject::new(signature(self.vm, recipe_signature), MethodKind::Closure(closure), holder);
                self.apply_method_recipe_metadata(&mut method, visibility, access_owner, origin, contracts, attributes, attributes_frozen)?;
                Ok(self.vm.heap.alloc(Object::Method(Box::new(method))))
            }
            MethodBodyV1::InheritedAlias { target } => {
                let holder = holder.as_ref().map(|class| self.resolve_class(class)).transpose()?;
                let mut method = MethodObject::new(signature(self.vm, recipe_signature), MethodKind::InheritedAlias, holder);
                method.inherited_alias = Some(InheritedMethodAliasRuntime {
                    target: match target {
                        InheritedAliasTargetV1::Direct => InheritedMethodAliasTarget::Direct,
                        InheritedAliasTargetV1::RouteArm { parent_rank } => InheritedMethodAliasTarget::RouteArm { parent_rank },
                    },
                    delegate: None,
                });
                self.apply_method_recipe_metadata(&mut method, visibility, access_owner, origin, contracts, attributes, attributes_frozen)?;
                Ok(self.vm.heap.alloc(Object::Method(Box::new(method))))
            }
            MethodBodyV1::AttributeProvided => {
                let holder = holder.as_ref().map(|class| self.resolve_class(class)).transpose()?;
                let mut method = MethodObject::new(signature(self.vm, recipe_signature), MethodKind::AttributeProvided, holder);
                self.apply_method_recipe_metadata(&mut method, visibility, access_owner, origin, contracts, attributes, attributes_frozen)?;
                Ok(self.vm.heap.alloc(Object::Method(Box::new(method))))
            }
        }
    }

    fn apply_method_recipe_metadata(
        &mut self,
        method: &mut MethodObject,
        visibility: VisibilityV1,
        access_owner: Option<StableClassRefV1>,
        origin: telos_compiler_artifact::executable::constant::MethodOriginV1,
        contracts: Option<Vec<telos_compiler_artifact::executable::constant::ContractRecipeV1>>,
        attributes: Vec<ConstantId>,
        attributes_frozen: bool,
    ) -> PhResult<()> {
        let access_owner = access_owner.as_ref().map(|class| self.resolve_class(class)).transpose()?;
        method.visibility = match visibility {
            VisibilityV1::Public => MemberVisibility::Public,
            VisibilityV1::Private => MemberVisibility::Private,
            VisibilityV1::Protected => MemberVisibility::Protected,
            VisibilityV1::Module => MemberVisibility::Module,
            VisibilityV1::Package => MemberVisibility::Package,
            VisibilityV1::Internal => MemberVisibility::Internal,
        };
        method.access_owner = access_owner;
        method.origin = RuntimeAccessOrigin {
            module: origin.module.as_ref().map(|module| self.resolve_module(module)).transpose()?,
            package: origin.package.as_ref().map(|module| self.resolve_module(module)).transpose()?,
            project: origin
                .project
                .as_ref()
                .map(telos_semantic::metadata::stable_identity::from_stable_project)
                .transpose()
                .map_err(internal)?,
        };
        method.contracts = contracts
            .map(|contracts| {
                contracts
                    .into_iter()
                    .map(|contract| Ok((self.vm.interner.intern(&contract.predicate), self.materialize_constant(contract.value)?)))
                    .collect::<PhResult<Vec<_>>>()
            })
            .transpose()?;
        method.attributes = attributes
            .into_iter()
            .map(|attribute| self.materialize_constant(attribute))
            .collect::<PhResult<Vec<_>>>()?;
        method.attributes_frozen = attributes_frozen;
        Ok(())
    }

    fn resolve_module(&self, module: &telos_type_meta::identity::StableModuleRef) -> PhResult<crate::heap::ObjRef> {
        let id = telos_semantic::metadata::stable_identity::from_stable_module(module).map_err(internal)?;
        self.vm
            .module_registry
            .get(&id)
            .map(|record| record.object)
            .ok_or_else(|| internal(format!("artifact module {id} is absent")))
    }
}

fn signature(vm: &mut VM, signature: MethodSignatureV1) -> Signature {
    let selector = vm.interner.intern(&signature.selector);
    let kind = match signature.kind {
        MethodSignatureKindV1::Method { slots } => SignatureKind::Method(slots),
        MethodSignatureKindV1::Getter => SignatureKind::Getter,
        MethodSignatureKindV1::Setter => SignatureKind::Setter,
        MethodSignatureKindV1::SubscriptGet { slots } => SignatureKind::SubscriptGet(slots),
        MethodSignatureKindV1::SubscriptSet { slots } => SignatureKind::SubscriptSet(slots),
    };
    let rest = signature.rest.map(|rest| {
        let labels = rest
            .fixed_labels
            .iter()
            .map(|label| vm.interner.intern(label))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let mode = match rest.mode {
            RestModeV1::Positional { param_index } => RestMode::Positional { param_index },
            RestModeV1::Labeled { param_index } => RestMode::Labeled { param_index },
            RestModeV1::Split {
                positional_param_index,
                labeled_param_index,
            } => RestMode::Split {
                positional_param_index,
                labeled_param_index,
            },
            RestModeV1::Complete { param_index } => RestMode::Complete { param_index },
        };
        RestLayout::new(rest.fixed_positionals, labels, mode)
    });
    Signature::new_with_arity(selector, kind, signature.positional_arity, rest)
}

pub(super) fn portable_selector_pattern(
    pattern: telos_compiler_artifact::executable::constant::SelectorPatternV1,
) -> PhResult<telos_common::selector::SelectorPattern> {
    use telos_common::selector::{SelectorBasePattern, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};
    use telos_compiler_artifact::executable::constant::{SelectorBaseV1, SelectorKindPatternV1, SelectorKindV1, SelectorSlotV1};
    let slot = |slot| match slot {
        SelectorSlotV1::Positional => SelectorSlot::Positional,
        SelectorSlotV1::Label { label } => SelectorSlot::Label(label),
    };
    let base = match pattern.base {
        SelectorBaseV1::Named { name } => SelectorBasePattern::Named(name),
        SelectorBaseV1::Subscript => SelectorBasePattern::Subscript,
        SelectorBaseV1::Any => SelectorBasePattern::Any,
    };
    let kind = match pattern.kind {
        SelectorKindPatternV1::Any => SelectorKindPattern::Any,
        SelectorKindPatternV1::AnyNamed => SelectorKindPattern::AnyNamed,
        SelectorKindPatternV1::NamedAccessors => SelectorKindPattern::NamedAccessors,
        SelectorKindPatternV1::AnySubscript => SelectorKindPattern::AnySubscript,
        SelectorKindPatternV1::Exact { kind } => SelectorKindPattern::Exact(match kind {
            SelectorKindV1::Getter => SelectorKind::Getter,
            SelectorKindV1::Setter => SelectorKind::Setter,
            SelectorKindV1::Method => SelectorKind::Method,
            SelectorKindV1::SubscriptGet => SelectorKind::SubscriptGet,
            SelectorKindV1::SubscriptSet => SelectorKind::SubscriptSet,
        }),
    };
    SelectorPattern::new(
        base,
        kind,
        pattern.prefix.into_iter().map(slot).collect::<Vec<_>>(),
        pattern.suffix.into_iter().map(slot).collect::<Vec<_>>(),
        pattern.has_gap,
    )
    .map_err(|error| internal(error.to_string()))
}

#[cfg(test)]
mod detached_method_reference_tests {
    use super::resolve_detached_method;
    use crate::heap::{ObjRef, Object};
    use crate::method::{MethodKind, MethodObject, Signature, SignatureKind};
    use crate::vm::VM;
    use slotmap::Key;
    use telos_semantic::metadata::stable_identity::from_stable_callable;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef};

    fn callable() -> StableCallableRef {
        StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "universe".into(),
                        version: "0.1.0".into(),
                    },
                    path: Box::new(["dependency".into()]),
                },
                path: Box::new(["Provider".into()]),
            }),
            side: StableDispatchSide::Instance,
            selector: "read".into(),
        }
    }

    #[test]
    fn reference_resolution_preserves_registered_identity_and_gc_rooting() {
        let mut vm = VM::new_native();
        let stable = callable();
        let runtime = from_stable_callable(&stable).expect("stable callable is canonical");
        let selector = vm.interner.intern("read");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Closure(ObjRef::null()),
        ))));
        vm.detached_method_objects.insert(runtime, method);

        let materialized = resolve_detached_method(&vm, &stable).expect("materialize canonical method reference");
        assert_eq!(materialized, method);
        vm.force_gc();

        let resolved_after_gc = resolve_detached_method(&vm, &stable).expect("resolve canonical method after GC");
        assert_eq!(resolved_after_gc, method);
        assert_eq!(resolved_after_gc, materialized, "GC preserves the dependency method object handle");
    }

    #[test]
    fn reference_resolution_fails_closed_for_missing_or_wrong_category_targets() {
        let mut vm = VM::new_native();
        let stable = callable();
        let missing = resolve_detached_method(&vm, &stable).expect_err("missing dependency target must fail");
        assert!(matches!(&missing, super::DetachedMethodResolutionError::MissingTarget { .. }));
        assert!(missing.to_string().contains("artifact.missing-detached-method-target"));

        let runtime = from_stable_callable(&stable).expect("stable callable is canonical");
        vm.detached_method_objects.insert(runtime.clone(), ObjRef::null());
        let stale = resolve_detached_method(&vm, &stable).expect_err("stale dependency object handle must fail without panicking");
        assert!(matches!(&stale, super::DetachedMethodResolutionError::StaleTarget { .. }));

        let wrong_category = vm.alloc_string_value("not a method".to_owned()).as_obj().expect("allocated string object");
        vm.detached_method_objects.insert(runtime, wrong_category);
        let mismatch = resolve_detached_method(&vm, &stable).expect_err("wrong target category must fail");
        assert!(matches!(&mismatch, super::DetachedMethodResolutionError::TargetCategoryMismatch { .. }));
        assert!(mismatch.to_string().contains("artifact.detached-method-target-category-mismatch"));
    }

    #[test]
    fn reference_resolution_rejects_unbound_stable_owner_identity() {
        use telos_type_meta::fingerprint::Fingerprint128;

        let vm = VM::new_native();
        let mut stable = callable();
        let telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) = &mut stable.owner else {
            unreachable!("test callable uses declaration owner");
        };
        owner.module.project = StableProjectRef::Session {
            session_fingerprint: Fingerprint128::ZERO,
        };

        let error = resolve_detached_method(&vm, &stable).expect_err("session identity is not portable to this VM");
        assert!(matches!(&error, super::DetachedMethodResolutionError::InvalidIdentity { .. }));
    }

    #[test]
    fn multiple_consumers_resolve_to_the_same_canonical_dependency_method() {
        let mut vm = VM::new_native();
        let stable = callable();
        let runtime = from_stable_callable(&stable).expect("stable callable is canonical");
        let selector = vm.interner.intern("read");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Closure(ObjRef::null()),
        ))));
        vm.detached_method_objects.insert(runtime, method);

        let consumer_a = resolve_detached_method(&vm, &stable).expect("consumer A resolves dependency method");
        let consumer_b = resolve_detached_method(&vm, &stable).expect("consumer B resolves dependency method");
        assert_eq!(consumer_a, method);
        assert_eq!(consumer_b, method);
        assert_eq!(consumer_a, consumer_b, "both consumers reuse one canonical dependency object");
    }
}
