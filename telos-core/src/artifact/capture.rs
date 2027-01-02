//! Capture of executable products emitted by the canonical Universe compiler.
//!
//! This module observes the existing emitter. It never constructs bytecode
//! from syntax and never retains build-VM handles in its output.

use crate::heap::{ObjRef, Object};
use crate::value::Value;
use crate::vm::{RuntimeOutput, VM};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use telos_compiler_artifact::executable::compatibility::{CompilationProfileV1, ExecutableCompatibilityV1, PortableNativeAnchorV1, PrimordialRoleV1};
use telos_compiler_artifact::executable::constant::ConstantRecipeV1;
use telos_compiler_artifact::executable::constant::NativeAnchorId;
use telos_compiler_artifact::executable::image::ExecutableImageV1;
use telos_compiler_artifact::executable::module::{
    PortableBootstrapModuleV1, PortableBootstrapPlanV1, PortableLinkedReadV1, PortableModuleV1, PortableSourceMapV1,
};
use telos_compiler_artifact::executable::prototype::{ConstantId, PortablePrototypeV1, PrototypeId, PrototypeOwnerV1, SemanticPoolId, SourceMapId};
use telos_compiler_artifact::executable::semantic::PortableSemanticPoolV1;
use telos_semantic::metadata::stable_identity::to_stable_module;
use telos_type_meta::identity::StableModuleRef;
use thiserror::Error;

struct MethodCaptureSnapshot {
    kind: crate::method::MethodKind,
    inherited_alias_target: Option<crate::method::InheritedMethodAliasTarget>,
    native_key: Option<telos_native_meta::PrimitiveKey>,
    trait_default_key: Option<telos_native_meta::NativeTraitDefaultKey>,
    module_function_key: Option<telos_native_meta::NativeModuleFunctionKey>,
    signature: crate::method::Signature,
    holder: Option<crate::heap::ClassId>,
    visibility: crate::method::MemberVisibility,
    access_owner: Option<crate::heap::ClassId>,
    origin: crate::method::RuntimeAccessOrigin,
    contracts: Option<Vec<(crate::interner::Symbol, Value)>>,
    attributes: Vec<Value>,
    attributes_frozen: bool,
    attribute_chain: bool,
}

enum ConstantObjectSnapshot {
    String(String),
    LargeInt(num_bigint::BigInt),
    Closure(crate::heap::ClosureObject),
    Vector(Vec<Value>),
    Array { frozen: bool, elements: Vec<Value> },
    Class,
    Module(telos_modules::ModuleId),
    SelectorPattern(telos_common::selector::SelectorPattern),
    Product,
    Method(MethodCaptureSnapshot),
    Unsupported(&'static str),
}

#[derive(Debug, Error)]
pub enum ExecutableCaptureError {
    #[error("canonical executable capture bootstrap failed: {0}")]
    Bootstrap(String),
    #[error("module {module:?}: compiler did not emit a closure initializer")]
    MissingInitializer { module: StableModuleRef },
    #[error("module {module:?}, prototype {owner:?}: executable semantic pools are not yet portable ({families})")]
    UnsupportedSemanticPool {
        module: StableModuleRef,
        owner: Box<PrototypeOwnerV1>,
        families: String,
    },
    #[error("module {module:?}, prototype {owner:?}, semantic family {family}: {reason}")]
    UnsupportedSemanticProduct {
        module: StableModuleRef,
        owner: Box<PrototypeOwnerV1>,
        family: &'static str,
        reason: String,
    },
    #[error("module {module:?}, prototype {owner:?}, constant {index}: unsupported executable constant {object_kind}")]
    UnsupportedConstant {
        module: StableModuleRef,
        owner: Box<PrototypeOwnerV1>,
        index: u32,
        object_kind: &'static str,
    },
    #[error("module {module:?}, prototype {owner:?}, constant {index}: native method has no captured ABI anchor for {binding_key}")]
    MissingNativeAnchor {
        module: StableModuleRef,
        owner: Box<PrototypeOwnerV1>,
        index: u32,
        binding_key: String,
    },
    #[error("canonical detached-method object {object:?} is registered under multiple callable identities")]
    AmbiguousCanonicalDetachedMethod { object: ObjRef },
    #[error("class {class:?}: executable artifacts cannot yet persist {hidden_slots} hidden attribute slot identities")]
    UnsupportedAttributeLayout {
        class: telos_type_meta::identity::StableDeclarationRef,
        hidden_slots: usize,
    },
    #[error("module {module:?}, prototype {owner:?}: template closure captures runtime upvalues")]
    CapturedTemplate { module: StableModuleRef, owner: Box<PrototypeOwnerV1> },
    #[error("prototype {owner:?} refers to a non-closure heap object")]
    InvalidClosureHandle { owner: Box<PrototypeOwnerV1> },
    #[error("module {module:?}, prototype {owner:?}: inconsistent emitted layout for {field}: {found} vs {expected}")]
    InconsistentLayout {
        module: StableModuleRef,
        owner: Box<PrototypeOwnerV1>,
        field: &'static str,
        found: usize,
        expected: usize,
    },
    #[error("executable image has unresolved or duplicate module {0:?}")]
    ModuleCoverage(StableModuleRef),
    #[error("executable image codec rejected captured products: {0}")]
    Codec(String),
}

/// Capture-time policy for semantic case-trait bytecode.
///
/// Production publication routes (`relower_full_universe_telosc` and
/// `build_full_package_telosc`) preserve compiler-emitted case rows for
/// fail-closed executable provenance validation (`validate_case_trait_sites`)
/// before admitting or writing any artifact bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaseCapturePolicy {
    #[allow(dead_code)]
    Reject,
    PreserveForValidation,
}

/// Builds the actual canonical executable image using the ordinary source
/// compiler and bytecode emitter in a disposable VM.
pub fn capture_canonical_universe_executable(
    canonical: &crate::modules::CanonicalUniverseProgram,
) -> Result<telos_compiler_artifact::executable::staging::StagedExecutableSectionV1, ExecutableCaptureError> {
    VM::build_canonical_executable_payload(canonical)
}

pub fn capture_canonical_universe_executable_with_attributes(
    canonical: &crate::modules::CanonicalUniverseProgram,
) -> Result<
    (
        telos_compiler_artifact::executable::staging::StagedExecutableSectionV1,
        Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
    ),
    ExecutableCaptureError,
> {
    VM::build_canonical_executable_payload_with_attributes(canonical)
}

#[cfg(test)]
pub(crate) fn capture_canonical_universe_executable_with_attributes_for_test(
    canonical: &crate::modules::CanonicalUniverseProgram,
    policy: CaseCapturePolicy,
) -> Result<
    (
        telos_compiler_artifact::executable::staging::StagedExecutableSectionV1,
        Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
    ),
    ExecutableCaptureError,
> {
    VM::build_canonical_executable_payload_with_attributes_for_test(canonical, policy)
}

/// Program whose emitted bytecode an [`ExecutableImageCapture`] records.
///
/// Universe capture records the canonical program; package capture records
/// exactly one package's owned modules from an ordinary compiled program
/// whose dependencies are earlier artifact generations.
pub(crate) trait CaptureSource {
    /// Compiled program supplying linked reads for captured modules.
    fn compiled(&self) -> &crate::modules::CompiledProgram;
    /// Modules this image must own, in any order.
    fn owned_modules(&self) -> Vec<telos_modules::ModuleId>;
    /// Whether the module initializer runs during image installation.
    fn is_eager(&self, id: &telos_modules::ModuleId) -> bool;
    /// Source text used for the portable line map.
    fn source_text(&self, id: &telos_modules::ModuleId) -> Option<std::sync::Arc<str>>;
    /// Path-free logical URI recorded in the source map.
    fn logical_uri(&self, id: &telos_modules::ModuleId) -> String;
    /// Semantic snapshot that owns the captured executable semantics.
    fn snapshot(&self) -> std::sync::Arc<telos_semantic::snapshot::SemanticSnapshot>;
    /// Whether classes owned by projects outside [`Self::owned_modules`] are
    /// upstream references the image must name but never carry.
    fn bounded_by_owned_projects(&self) -> bool {
        false
    }
}

impl CaptureSource for crate::modules::CanonicalUniverseProgram {
    fn compiled(&self) -> &crate::modules::CompiledProgram {
        self.program()
    }
    fn owned_modules(&self) -> Vec<telos_modules::ModuleId> {
        self.program().modules.keys().cloned().collect()
    }
    fn is_eager(&self, id: &telos_modules::ModuleId) -> bool {
        self.bootstrap_order().contains(id)
    }
    fn source_text(&self, id: &telos_modules::ModuleId) -> Option<std::sync::Arc<str>> {
        self.source_index().unit(id).map(|unit| unit.text.clone())
    }
    fn logical_uri(&self, id: &telos_modules::ModuleId) -> String {
        telos_modules::identity::universe_module_uri(id).unwrap_or_else(|| id.to_string())
    }
    fn snapshot(&self) -> std::sync::Arc<telos_semantic::snapshot::SemanticSnapshot> {
        self.formal_image().snapshot().clone()
    }
}

/// One package's owned modules inside an ordinary compiled program.
pub(crate) struct PackageCaptureSource<'a> {
    /// Program compiled over the package's prefix artifact authority.
    pub(crate) program: &'a crate::modules::CompiledProgram,
    /// Exact package-owned modules.
    pub(crate) scope: BTreeSet<telos_modules::ModuleId>,
    /// Package compilation snapshot.
    pub(crate) snapshot: std::sync::Arc<telos_semantic::snapshot::SemanticSnapshot>,
}

impl CaptureSource for PackageCaptureSource<'_> {
    fn compiled(&self) -> &crate::modules::CompiledProgram {
        self.program
    }
    fn owned_modules(&self) -> Vec<telos_modules::ModuleId> {
        self.scope.iter().cloned().collect()
    }
    fn is_eager(&self, id: &telos_modules::ModuleId) -> bool {
        self.scope.contains(id)
    }
    fn source_text(&self, id: &telos_modules::ModuleId) -> Option<std::sync::Arc<str>> {
        self.program.modules.get(id).and_then(|module| module.source_text.clone())
    }
    fn logical_uri(&self, id: &telos_modules::ModuleId) -> String {
        let stable = to_stable_module(id);
        format!("telos-package:{}", stable.path.join("."))
    }
    fn snapshot(&self) -> std::sync::Arc<telos_semantic::snapshot::SemanticSnapshot> {
        self.snapshot.clone()
    }
    fn bounded_by_owned_projects(&self) -> bool {
        true
    }
}

pub(crate) struct ExecutableImageCapture {
    image: ExecutableImageV1,
    semantic_snapshot: std::sync::Arc<telos_semantic::snapshot::SemanticSnapshot>,
    source_ids: BTreeMap<telos_modules::ModuleId, SourceMapId>,
    prototype_by_closure: HashMap<ObjRef, PrototypeId>,
    constant_by_object: HashMap<ObjRef, ConstantId>,
    visiting_constants: HashSet<ObjRef>,
    nested_ordinals: HashMap<u32, u32>,
    captured_modules: BTreeSet<StableModuleRef>,
    captured_detached_callables: BTreeSet<telos_type_meta::identity::StableCallableRef>,
    rooted_objects: HashSet<ObjRef>,
    native_anchor_by_key: HashMap<telos_native_meta::PrimitiveKey, NativeAnchorId>,
    trait_default_anchor_by_key: HashMap<telos_native_meta::NativeTraitDefaultKey, NativeAnchorId>,
    module_function_anchor_by_key: HashMap<telos_native_meta::NativeModuleFunctionKey, NativeAnchorId>,
    root_depth: Option<usize>,
    /// Projects whose classes this image carries; `None` carries every class.
    local_projects: Option<BTreeSet<telos_type_meta::identity::StableProjectRef>>,
    captured_hidden_layouts: Vec<telos_compiler_artifact::attribute::PortableClassHiddenLayoutV1>,
    captured_attribute_methods: Vec<(ObjRef, telos_modules::ModuleId, bool)>,
    failure: Option<ExecutableCaptureError>,
    case_capture_policy: CaseCapturePolicy,
}

impl ExecutableImageCapture {
    pub(crate) fn new(canonical: &dyn CaptureSource) -> Self {
        Self::new_with_case_capture_policy(canonical, CaseCapturePolicy::PreserveForValidation)
    }

    pub(crate) fn new_with_case_capture_policy(canonical: &dyn CaptureSource, case_capture_policy: CaseCapturePolicy) -> Self {
        let mut source_ids = BTreeMap::new();
        let mut source_maps = Vec::new();
        let mut source_units = canonical
            .owned_modules()
            .into_iter()
            .filter_map(|id| canonical.source_text(&id).map(|text| (id, text)))
            .collect::<Vec<_>>();
        source_units.sort_by_key(|(id, _)| to_stable_module(id));

        for (id, unit) in source_units {
            let map_id = SourceMapId(u32::try_from(source_maps.len()).expect("canonical module count fits u32"));
            source_ids.insert(id.clone(), map_id);
            let mut line_starts = vec![0];
            line_starts.extend(unit.match_indices('\n').map(|(index, _)| (index + 1) as u64));
            source_maps.push(PortableSourceMapV1 {
                logical_uri: canonical.logical_uri(&id),
                module: to_stable_module(&id),
                line_starts,
                source_span: None,
            });
        }

        let image = ExecutableImageV1 {
            compatibility: ExecutableCompatibilityV1::current(CompilationProfileV1::Debug, &[], &[]).expect("empty native executable ABI has a valid digest"),
            modules: Vec::new(),
            prototypes: Vec::new(),
            constants: Vec::new(),
            semantic_pools: Vec::new(),
            classes: Vec::new(),
            native_anchors: Vec::<PortableNativeAnchorV1>::new(),
            primordial_roles: Vec::<PrimordialRoleV1>::new(),
            source_maps,
            detached_methods: Vec::new(),
            bootstrap: PortableBootstrapPlanV1 {
                native_runtime_roles: Vec::new(),
                eager_modules: Vec::new(),
                deferred_modules: Vec::new(),
                required_declarations: Vec::new(),
            },
        };

        Self {
            image,
            semantic_snapshot: canonical.snapshot(),
            source_ids,
            prototype_by_closure: HashMap::new(),
            constant_by_object: HashMap::new(),
            visiting_constants: HashSet::new(),
            nested_ordinals: HashMap::new(),
            captured_modules: BTreeSet::new(),
            captured_detached_callables: BTreeSet::new(),
            rooted_objects: HashSet::new(),
            native_anchor_by_key: HashMap::new(),
            trait_default_anchor_by_key: HashMap::new(),
            module_function_anchor_by_key: HashMap::new(),
            root_depth: None,
            local_projects: canonical
                .bounded_by_owned_projects()
                .then(|| canonical.owned_modules().iter().map(|id| to_stable_module(id).project).collect()),
            captured_hidden_layouts: Vec::new(),
            captured_attribute_methods: Vec::new(),
            failure: None,
            case_capture_policy,
        }
    }

    /// Captures the VM-free native ABI floor and all required primordial class
    /// roles before any Universe initializer runs. The anchor owner comes from
    /// the native metadata key; runtime class objects are used only to capture
    /// their allocation/layout recipes.
    pub(crate) fn capture_native_anchors(&mut self, vm: &mut VM) {
        if self.failure.is_some() {
            return;
        }

        enum AnchorKey {
            Method(telos_native_meta::PrimitiveKey),
            TraitDefault(telos_native_meta::NativeTraitDefaultKey),
            ModuleFunction(telos_native_meta::NativeModuleFunctionKey),
        }

        let catalog_fingerprint = telos_native_surface::catalog_fingerprint();
        let mut anchors = Vec::with_capacity(crate::native::PRIMITIVES.len() + crate::native::MODULE_FUNCTION_PRIMITIVES.len());
        for descriptor in crate::native::PRIMITIVES {
            let key = descriptor.surface.key;
            let binding_key = crate::native::primitive_binding_key(key);
            let selector = vm.interner.intern(key.selector);
            let signature = descriptor.runtime_signature(vm, selector);
            let signature = crate::artifact::project::project_method_signature(&signature, &vm.interner);
            let owner = telos_compiler_artifact::executable::constant::StableClassRefV1 {
                declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(key.owner)),
                side: match key.side {
                    telos_native_meta::NativeDispatch::Instance => telos_type_meta::identity::StableDispatchSide::Instance,
                    telos_native_meta::NativeDispatch::Class => telos_type_meta::identity::StableDispatchSide::Class,
                },
            };
            let abi = match descriptor.abi {
                telos_native_meta::PrimitiveAbi::Value => "value",
                telos_native_meta::PrimitiveAbi::Shape => "shape",
            };
            let contract_identity = format!("native-surface-catalog-v1:{}:primitive-abi:{abi}", hex_digest(&catalog_fingerprint.0));
            anchors.push((
                AnchorKey::Method(key),
                PortableNativeAnchorV1 {
                    binding_key,
                    owner,
                    signature,
                    contract_identity: Some(contract_identity),
                },
            ));
        }
        for descriptor in crate::native::MODULE_FUNCTION_PRIMITIVES {
            let key = descriptor.key;
            let module_id = match crate::native::registry::module_function_module_id(key) {
                Ok(id) => id,
                Err(error) => {
                    self.failure = Some(ExecutableCaptureError::Codec(error));
                    return;
                }
            };
            let binding_key = crate::native::registry::module_function_binding_key(key);
            let signature = descriptor.runtime_signature(vm);
            let signature = crate::artifact::project::project_method_signature(&signature, &vm.interner);
            let owner = telos_compiler_artifact::executable::constant::StableClassRefV1 {
                declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::identity::module_behavior_declaration(
                    module_id,
                )),
                side: telos_type_meta::identity::StableDispatchSide::Instance,
            };
            let abi = match descriptor.entry {
                crate::native::PrimitiveEntry::Value(_) => "value",
                crate::native::PrimitiveEntry::Shape(_) => "shape",
            };
            let contract_identity = format!("native-module-function-v1:{}:primitive-abi:{abi}", hex_digest(&catalog_fingerprint.0));
            anchors.push((
                AnchorKey::ModuleFunction(key),
                PortableNativeAnchorV1 {
                    binding_key,
                    owner,
                    signature,
                    contract_identity: Some(contract_identity),
                },
            ));
        }
        for descriptor in crate::native::TRAIT_DEFAULT_PRIMITIVES {
            match super::validate::expected_trait_default_anchor(descriptor, &catalog_fingerprint.0) {
                Ok(anchor) => anchors.push((AnchorKey::TraitDefault(descriptor.key), anchor)),
                Err(error) => {
                    self.failure = Some(ExecutableCaptureError::Codec(error.to_string()));
                    return;
                }
            }
        }
        anchors.sort_by(|(_, left), (_, right)| left.binding_key.cmp(&right.binding_key));
        for (kind, anchor) in anchors {
            let id = match u32::try_from(self.image.native_anchors.len()) {
                Ok(id) => NativeAnchorId(id),
                Err(_) => {
                    self.failure = Some(ExecutableCaptureError::Codec("native anchor count exceeds u32".into()));
                    return;
                }
            };
            let duplicate = match kind {
                AnchorKey::Method(key) => self.native_anchor_by_key.insert(key, id).is_some(),
                AnchorKey::TraitDefault(key) => self.trait_default_anchor_by_key.insert(key, id).is_some(),
                AnchorKey::ModuleFunction(key) => self.module_function_anchor_by_key.insert(key, id).is_some(),
            };
            if duplicate {
                self.failure = Some(ExecutableCaptureError::Codec(format!("duplicate native anchor key {}", anchor.binding_key)));
                return;
            }
            self.image.native_anchors.push(anchor);
        }

        for binding in telos_native_meta::UNIVERSE_BINDINGS {
            let class = vm.universe.classes.resolve(binding.key);
            let reference = telos_compiler_artifact::executable::constant::StableClassRefV1 {
                declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&telos_semantic::core_surface::universe_declaration(binding.key)),
                side: telos_type_meta::identity::StableDispatchSide::Instance,
            };
            if let Err(error) = self.capture_runtime_class(vm, class, &reference) {
                self.failure = Some(error);
                return;
            }
        }
    }

    pub(crate) fn capture_module(&mut self, vm: &mut VM, canonical: &dyn CaptureSource, id: &telos_modules::ModuleId, closure: ObjRef) {
        if self.failure.is_some() {
            return;
        }
        if let Err(error) = self.capture_module_inner(vm, canonical, id, closure) {
            self.failure = Some(error);
        }
    }

    pub(crate) fn capture_detached_methods(&mut self, vm: &mut VM) {
        if self.failure.is_some() {
            return;
        }
        let mut methods = vm
            .detached_method_objects
            .iter()
            .map(|(callable, method)| (callable.clone(), *method))
            .collect::<Vec<_>>();
        methods.sort_by(|(left, _), (right, _)| left.cmp(right));
        for (callable, method) in methods {
            let stable_callable = telos_semantic::metadata::stable_identity::to_stable_callable(&callable);
            let owner_project = match &stable_callable.owner {
                telos_type_meta::identity::StableCallableOwnerRef::Declaration(declaration) => &declaration.module.project,
                telos_type_meta::identity::StableCallableOwnerRef::Variant(variant) => &variant.owner.module.project,
                telos_type_meta::identity::StableCallableOwnerRef::Conformance(implementation) => &implementation.module.project,
            };
            if self.local_projects.as_ref().is_some_and(|local| !local.contains(owner_project)) {
                continue;
            }
            if !self.captured_detached_callables.insert(stable_callable.clone()) {
                continue;
            }
            let owner = PrototypeOwnerV1::Callable {
                callable: stable_callable.clone(),
            };
            let closure = match vm.heap.get(method) {
                Object::Method(method) => match method.kind {
                    crate::method::MethodKind::Closure(closure) => Some(closure),
                    crate::method::MethodKind::Primitive(_)
                    | crate::method::MethodKind::ModuleProjection(_)
                    | crate::method::MethodKind::RouteHead
                    | crate::method::MethodKind::AttributeProvided
                    | crate::method::MethodKind::ProxyStub
                    | crate::method::MethodKind::InheritedAlias => None,
                },
                _ => None,
            };
            if let Some(closure) = closure
                && let Err(error) = self.capture_closure(vm, closure, owner.clone())
            {
                self.failure = Some(error);
                return;
            }
            let module = callable.owner.module();
            let index = self.image.constants.len();
            match self.capture_constant(vm, Value::obj(method), module, &owner, index) {
                Ok(method_constant) => self
                    .image
                    .detached_methods
                    .push(telos_compiler_artifact::executable::module::PortableDetachedMethodV1 {
                        callable: stable_callable,
                        method_constant,
                    }),
                Err(error) => {
                    self.failure = Some(error);
                    return;
                }
            }
        }
    }

    pub(crate) fn capture_class_layouts(&mut self, vm: &VM, module: &telos_modules::ModuleId) {
        if self.failure.is_some() {
            return;
        }
        let mut layouts = vm
            .field_layouts
            .iter()
            .filter(|(key, _)| vm.heap.module(key.module).id == *module)
            .map(|(key, layout)| (*key, layout.clone()))
            .collect::<Vec<_>>();
        layouts.sort_by_key(|(key, _)| vm.interner.lookup(key.name).to_owned());
        for (key, layout) in layouts {
            if let Err(error) = self.capture_class_layout(vm, key, &layout) {
                self.failure = Some(error);
                return;
            }
        }
        if let Err(error) = self.capture_generated_class_layouts(vm, module) {
            self.failure = Some(error);
        }
    }

    fn capture_generated_class_layouts(&mut self, vm: &VM, module: &telos_modules::ModuleId) -> Result<(), ExecutableCaptureError> {
        let sum_data_class = self.class_reference(vm, vm.universe.classes.sum_data_class)?;
        let sum_data_class_side = self.class_reference(vm, vm.heap.class(vm.universe.classes.sum_data_class).class)?;
        let data_class = self.class_reference(vm, vm.universe.classes.data_class)?;
        let data_class_side = self.class_reference(vm, vm.heap.class(vm.universe.classes.data_class).class)?;
        let metaclass_instance = self.class_reference(vm, vm.universe.classes.metaclass_class)?;

        let enum_owners = self
            .semantic_snapshot
            .enum_semantics
            .iter_module(module)
            .map(|(owner, _)| telos_semantic::metadata::stable_identity::to_stable_declaration(owner))
            .collect::<Vec<_>>();
        let data_owners = self
            .semantic_snapshot
            .data_semantics
            .iter_module(module)
            .map(|(owner, _)| telos_semantic::metadata::stable_identity::to_stable_declaration(owner))
            .collect::<Vec<_>>();
        for declaration in enum_owners {
            self.capture_generated_nominal_layout(declaration, false, &sum_data_class, &sum_data_class_side, &metaclass_instance);
        }
        for declaration in data_owners {
            self.capture_generated_nominal_layout(declaration, true, &data_class, &data_class_side, &metaclass_instance);
        }
        Ok(())
    }

    fn capture_generated_nominal_layout(
        &mut self,
        declaration: telos_type_meta::identity::StableDeclarationRef,
        native_repr: bool,
        object_class: &telos_compiler_artifact::executable::constant::StableClassRefV1,
        object_class_side: &telos_compiler_artifact::executable::constant::StableClassRefV1,
        metaclass_instance: &telos_compiler_artifact::executable::constant::StableClassRefV1,
    ) {
        use telos_compiler_artifact::executable::constant::StableClassRefV1;
        use telos_compiler_artifact::executable::module::{PortableClassAllocationV1, PortableClassRecipeV2};
        use telos_type_meta::identity::StableDispatchSide;

        let instance = StableClassRefV1 {
            declaration: declaration.clone(),
            side: StableDispatchSide::Instance,
        };
        let class_side = StableClassRefV1 {
            declaration,
            side: StableDispatchSide::Class,
        };
        if !self.image.classes.iter().any(|row| row.class == instance) {
            self.image.classes.push(PortableClassRecipeV2 {
                class: instance.clone(),
                allocation: PortableClassAllocationV1::SourceDeclared,
                superclass: Some(object_class.clone()),
                metaclass: Some(class_side.clone()),
                fields: vec![],
                field_count: 0,
                immutable_slots: vec![],
                native_repr,
                sealed: false,
                is_abstract: false,
                is_base: false,
            });
        }
        if !self.image.classes.iter().any(|row| row.class == class_side) {
            self.image.classes.push(PortableClassRecipeV2 {
                class: class_side,
                allocation: PortableClassAllocationV1::SourceDeclared,
                superclass: Some(object_class_side.clone()),
                metaclass: Some(metaclass_instance.clone()),
                fields: vec![],
                field_count: 0,
                immutable_slots: vec![],
                native_repr: false,
                sealed: false,
                is_abstract: false,
                is_base: false,
            });
        }
    }

    fn capture_class_layout(&mut self, vm: &VM, key: crate::vm::ClassKey, layout: &crate::vm::ClassLayout) -> Result<(), ExecutableCaptureError> {
        use telos_compiler_artifact::executable::constant::StableClassRefV1;
        use telos_compiler_artifact::executable::module::{PortableClassAllocationV1, PortableClassRecipeV2, PortableFieldLayoutV1};
        use telos_type_meta::identity::StableDispatchSide;

        let module = vm.heap.module(key.module).id.clone();
        let name = vm.interner.lookup(key.name);
        let declaration = vm
            .typing_registry
            .declaration_identity(&module, name)
            .cloned()
            .unwrap_or_else(|| telos_type_meta::identity::StableDeclarationRef {
                module: to_stable_module(&module),
                path: Box::new([name.into()]),
            });
        let instance = StableClassRefV1 {
            declaration: declaration.clone(),
            side: StableDispatchSide::Instance,
        };
        let class_side = StableClassRefV1 {
            declaration: declaration.clone(),
            side: StableDispatchSide::Class,
        };
        let parent = vm.class_parents.get(&key).copied();
        if !layout.hidden_attribute_slots.is_empty() {
            let base_field_count = parent
                .and_then(|parent_key| vm.field_layouts.get(&parent_key))
                .map_or(0, |parent_layout| usize::from(parent_layout.field_count));
            let own_ordinary_fields = layout.field_slots.values().filter(|slot| usize::from(**slot) >= base_field_count).count();
            let mut slots = Vec::with_capacity(layout.hidden_attribute_slots.len());
            for ((application, slot_key), slot_offset) in &layout.hidden_attribute_slots {
                let reservation_ordinal = usize::from(*slot_offset)
                    .checked_sub(base_field_count + own_ordinary_fields)
                    .and_then(|ordinal| u32::try_from(ordinal).ok())
                    .ok_or_else(|| {
                        ExecutableCaptureError::Codec(format!(
                            "hidden attribute slot offset {slot_offset} for `{}` underflows base({base_field_count}) + ordinary({own_ordinary_fields})",
                            declaration.path.join("::")
                        ))
                    })?;
                slots.push(telos_compiler_artifact::attribute::PortableHiddenSlotRecipeV1 {
                    application: portable_attribute_application_id(
                        application,
                        vm.pending_metadata_project_universe.as_deref().expect("artifact VM has project authority"),
                    ),
                    key: slot_key.to_string(),
                    reservation_ordinal,
                });
            }
            slots.sort_by_key(|slot| slot.reservation_ordinal);
            if !self.captured_hidden_layouts.iter().any(|row| row.class == instance) {
                self.captured_hidden_layouts
                    .push(telos_compiler_artifact::attribute::PortableClassHiddenLayoutV1 {
                        class: instance.clone(),
                        slots,
                    });
            }
        }
        let (parent_instance, parent_class) = if let Some(parent) = parent {
            let parent_module = vm.heap.module(parent.module).id.clone();
            let parent_name = vm.interner.lookup(parent.name);
            let parent_declaration = vm
                .typing_registry
                .declaration_identity(&parent_module, parent_name)
                .cloned()
                .unwrap_or_else(|| telos_type_meta::identity::StableDeclarationRef {
                    module: to_stable_module(&parent_module),
                    path: Box::new([parent_name.into()]),
                });
            (
                StableClassRefV1 {
                    declaration: parent_declaration.clone(),
                    side: StableDispatchSide::Instance,
                },
                StableClassRefV1 {
                    declaration: parent_declaration,
                    side: StableDispatchSide::Class,
                },
            )
        } else {
            let object = self.class_reference(vm, vm.universe.classes.object_class)?;
            let object_meta = self.class_reference(vm, vm.heap.class(vm.universe.classes.object_class).class)?;
            (object, object_meta)
        };
        let metaclass = self.class_reference(vm, vm.universe.classes.metaclass_class)?;
        let mut instance_fields = layout
            .field_slots
            .iter()
            .map(|(field, slot)| PortableFieldLayoutV1 {
                name: vm.interner.lookup(*field).to_owned(),
                slot: u32::from(*slot),
            })
            .collect::<Vec<_>>();
        instance_fields.sort_by_key(|field| field.slot);
        let mut class_fields = layout
            .static_field_slots
            .iter()
            .map(|(field, slot)| PortableFieldLayoutV1 {
                name: vm.interner.lookup(*field).to_owned(),
                slot: u32::from(*slot),
            })
            .collect::<Vec<_>>();
        class_fields.sort_by_key(|field| field.slot);
        let mut instance_immutable = layout.immutable_instance_slots.iter().map(|slot| u32::from(*slot)).collect::<Vec<_>>();
        instance_immutable.sort_unstable();
        let mut class_immutable = layout.immutable_static_slots.iter().map(|slot| u32::from(*slot)).collect::<Vec<_>>();
        class_immutable.sort_unstable();

        if !self.image.classes.iter().any(|row| row.class == instance) {
            self.image.classes.push(PortableClassRecipeV2 {
                class: instance,
                allocation: PortableClassAllocationV1::SourceDeclared,
                superclass: Some(parent_instance),
                metaclass: Some(class_side.clone()),
                fields: instance_fields,
                field_count: u32::from(layout.field_count),
                immutable_slots: instance_immutable,
                native_repr: false,
                sealed: vm.sealed_classes.contains_key(&key),
                is_abstract: layout.is_abstract,
                is_base: layout.is_base,
            });
        }
        if !self.image.classes.iter().any(|row| row.class == class_side) {
            self.image.classes.push(PortableClassRecipeV2 {
                class: class_side,
                allocation: PortableClassAllocationV1::SourceDeclared,
                superclass: Some(parent_class),
                metaclass: Some(metaclass),
                fields: class_fields,
                field_count: u32::from(layout.static_field_count),
                immutable_slots: class_immutable,
                native_repr: false,
                sealed: vm.sealed_classes.contains_key(&key),
                is_abstract: false,
                is_base: layout.is_base,
            });
        }
        Ok(())
    }

    fn capture_module_inner(
        &mut self,
        vm: &mut VM,
        canonical: &dyn CaptureSource,
        id: &telos_modules::ModuleId,
        closure: ObjRef,
    ) -> Result<(), ExecutableCaptureError> {
        let stable_module = to_stable_module(id);
        if !self.captured_modules.insert(stable_module.clone()) {
            return Err(ExecutableCaptureError::ModuleCoverage(stable_module));
        }
        self.root(vm, closure);
        let source = *self
            .source_ids
            .get(id)
            .ok_or_else(|| ExecutableCaptureError::MissingInitializer { module: stable_module.clone() })?;
        let owner = PrototypeOwnerV1::ModuleInitializer { module: stable_module.clone() };
        let initializer = self.capture_closure(vm, closure, owner)?;
        let compiled = canonical
            .compiled()
            .modules
            .get(id)
            .ok_or_else(|| ExecutableCaptureError::MissingInitializer { module: stable_module.clone() })?;
        let eager = canonical.is_eager(id);
        let linked_reads = compiled
            .linked_reads
            .iter()
            .map(|read| match read {
                telos_modules::LinkedReadSpec::Module(module) => PortableLinkedReadV1::Module {
                    module: to_stable_module(module),
                },
                telos_modules::LinkedReadSpec::Binding(binding) => PortableLinkedReadV1::Binding {
                    module: to_stable_module(&binding.module),
                    name: binding.name.to_string(),
                },
            })
            .collect();
        self.image.modules.push(PortableModuleV1 {
            identity: stable_module.clone(),
            initializer,
            linked_reads,
            source,
            eager,
        });
        if eager {
            self.image.bootstrap.eager_modules.push(PortableBootstrapModuleV1 {
                module: stable_module,
                initializer,
            });
        } else {
            self.image.bootstrap.deferred_modules.push(stable_module);
        }
        Ok(())
    }

    fn capture_closure(&mut self, vm: &mut VM, closure_ref: ObjRef, owner: PrototypeOwnerV1) -> Result<PrototypeId, ExecutableCaptureError> {
        if let Some(prototype) = self.prototype_by_closure.get(&closure_ref) {
            return Ok(*prototype);
        }
        self.root(vm, closure_ref);
        let closure = match vm.heap.get(closure_ref) {
            Object::Closure(closure) => (**closure).clone(),
            _ => return Err(ExecutableCaptureError::InvalidClosureHandle { owner: Box::new(owner) }),
        };
        let module_id = vm.heap.module(closure.module).id.clone();
        let stable_module = to_stable_module(&module_id);
        if !closure.upvalues.is_empty() || matches!(closure.bilateral_capture, Some(crate::vm::retained_bilateral::BilateralCapture::Bound(_))) {
            return Err(ExecutableCaptureError::CapturedTemplate {
                module: stable_module,
                owner: Box::new(owner),
            });
        }
        let source = *self.source_ids.get(&module_id).ok_or_else(|| {
            if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
                eprintln!(
                    "[CAPTURE] missing source for {module_id} owner={owner:?} sources={:?}",
                    self.source_ids.keys().map(|m| m.to_string()).collect::<Vec<_>>()
                );
                for (i, p) in self.image.prototypes.iter().enumerate() {
                    eprintln!("  proto {i}: {:?}", p.owner);
                }
            }
            ExecutableCaptureError::MissingInitializer { module: stable_module.clone() }
        })?;
        let needs_intrinsic_context = closure.needs_intrinsic_context;
        let callable = closure.callable;
        let has_case_trait_products = callable
            .chunk
            .code
            .iter()
            .any(|instruction| matches!(instruction, crate::bytecode::Bytecode::InvokeCaseTraitRequirement { .. }))
            || !callable.chunk.case_trait_sites.is_empty()
            || !callable.chunk.case_provenance_anchors.is_empty()
            || !callable.chunk.case_checked_call_contexts.is_empty()
            || !callable.chunk.portable_case_trait_sites.is_empty()
            || !callable.chunk.portable_case_provenance_anchors.is_empty()
            || callable.chunk.portable_case_metadata_owner.is_some();
        if self.case_capture_policy == CaseCapturePolicy::Reject && has_case_trait_products {
            return Err(ExecutableCaptureError::UnsupportedSemanticProduct {
                module: stable_module,
                owner: Box::new(owner),
                family: "case trait invocation",
                reason: "portable case-trait site and operand provenance validation is not yet enabled".into(),
            });
        }
        let prototype_id =
            PrototypeId(u32::try_from(self.image.prototypes.len()).map_err(|_| ExecutableCaptureError::Codec("prototype index exceeds u32".into()))?);
        let semantics = SemanticPoolId(
            u32::try_from(self.image.semantic_pools.len()).map_err(|_| ExecutableCaptureError::Codec("semantic pool index exceeds u32".into()))?,
        );
        self.image.semantic_pools.push(empty_semantic_pool());
        self.image.prototypes.push(PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: owner.clone(),
            code: Vec::new(),
            constants: Vec::new(),
            max_slots: 0,
            arity: 0,
            upvalues: Vec::new(),
            parameters: telos_compiler_artifact::executable::prototype::ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: Vec::new(),
                rest: None,
            },
            name: String::new(),
            local_names: Vec::new(),
            source,
            semantics,
            spans: Vec::new(),
            send_sites: Vec::new(),
            proxy_creation_sites: Vec::new(),
            family_restriction_sites: Vec::new(),
            resolved_call_environments: Vec::new(),
            variant_constructions: Vec::new(),
            case_trait_sites: Vec::new(),
            case_provenance_anchors: Vec::new(),
        });
        self.prototype_by_closure.insert(closure_ref, prototype_id);

        let mut constants = Vec::with_capacity(callable.chunk.constants.len());
        for (index, value) in callable.chunk.constants.iter().copied().enumerate() {
            constants.push(self.capture_constant(vm, value, &module_id, &owner, index)?);
        }
        if callable.chunk.send_sites.values().any(|site| site.tuple_at().is_some()) {
            let (_, body) = super::tuple_body_owner(&self.image, prototype_id.0 as usize)
                .ok_or_else(|| ExecutableCaptureError::Codec("Tuple operation has no lexical body".into()))?;
            if callable
                .chunk
                .send_sites
                .values()
                .filter_map(|s| s.tuple_at())
                .any(|at| at.owner.as_ref() != &body)
            {
                return Err(ExecutableCaptureError::Codec("Tuple operation disagrees with lexical body".into()));
            }
        }
        let projected_semantics = crate::artifact::semantic::project_semantic_pool(
            vm,
            &self.semantic_snapshot,
            &callable.chunk.executable_semantics,
            &constants,
            crate::artifact::semantic::ChunkSideTables {
                prototype_owner: Some(&owner),
                portable_case_metadata_owner: callable.chunk.portable_case_metadata_owner.as_ref(),
                send_sites: &callable.chunk.send_sites,
                proxy_creation_sites: &callable.chunk.proxy_creation_sites,
                family_restriction_sites: &callable.chunk.family_restriction_sites,
                type_test_surfaces: &callable.chunk.type_test_surfaces,
                resolved_call_environments: &callable.chunk.resolved_call_environments,
                variant_constructions: &callable.chunk.variant_constructions,
                case_trait_sites: &callable.chunk.case_trait_sites,
                case_provenance_anchors: &callable.chunk.case_provenance_anchors,
                portable_case_trait_sites: &callable.chunk.portable_case_trait_sites,
                portable_case_provenance_anchors: &callable.chunk.portable_case_provenance_anchors,
                native_anchor_by_key: &self.native_anchor_by_key,
            },
        )
        .map_err(|error| ExecutableCaptureError::UnsupportedSemanticProduct {
            module: stable_module.clone(),
            owner: Box::new(owner.clone()),
            family: error.family,
            reason: error.reason,
        })?;
        self.image.semantic_pools[semantics.0 as usize] = projected_semantics.pool;
        let relocations = crate::artifact::project::PrototypeRelocations {
            constants,
            source,
            semantics,
            send_sites: projected_semantics.send_sites,
            proxy_creation_sites: projected_semantics.proxy_creation_sites,
            family_restriction_sites: projected_semantics.family_restriction_sites,
            resolved_call_environments: projected_semantics.resolved_call_environments,
            variant_constructions: projected_semantics.variant_constructions,
            case_trait_sites: projected_semantics.case_trait_sites,
            case_provenance_anchors: projected_semantics.case_provenance_anchors,
        };
        let mut projected = crate::artifact::project::project_callable_prototype(&callable, &vm.interner, owner, relocations)
            .map_err(|error| ExecutableCaptureError::Codec(error.to_string()))?;
        projected.needs_intrinsic_context = needs_intrinsic_context;
        self.image.prototypes[prototype_id.0 as usize] = projected;
        Ok(prototype_id)
    }

    fn capture_constant(
        &mut self,
        vm: &mut VM,
        value: Value,
        module: &telos_modules::ModuleId,
        owner: &PrototypeOwnerV1,
        index: usize,
    ) -> Result<ConstantId, ExecutableCaptureError> {
        if value.is_obj() {
            let object = value.as_obj().expect("object-tagged Value has ObjRef");
            self.root(vm, object);
            if let Some(id) = self.constant_by_object.get(&object) {
                return Ok(*id);
            }
            if !self.visiting_constants.insert(object) {
                return Err(self.unsupported(module, owner, index, "constant graph cycle"));
            }
            let recipe = self.capture_object(vm, object, module, owner, index)?;
            self.visiting_constants.remove(&object);
            let id = ConstantId(u32::try_from(self.image.constants.len()).map_err(|_| ExecutableCaptureError::Codec("constant index exceeds u32".into()))?);
            self.image.constants.push(recipe);
            self.constant_by_object.insert(object, id);
            return Ok(id);
        }

        let recipe = project_immediate_constant(value, |symbol| vm.interner.lookup(symbol).to_owned())
            .ok_or_else(|| self.unsupported(module, owner, index, "non-portable immediate value"))?;
        let id = ConstantId(u32::try_from(self.image.constants.len()).map_err(|_| ExecutableCaptureError::Codec("constant index exceeds u32".into()))?);
        self.image.constants.push(recipe);
        Ok(id)
    }

    fn capture_object(
        &mut self,
        vm: &mut VM,
        object: ObjRef,
        module: &telos_modules::ModuleId,
        owner: &PrototypeOwnerV1,
        index: usize,
    ) -> Result<ConstantRecipeV1, ExecutableCaptureError> {
        let snapshot = match vm.heap.get(object) {
            Object::Str(value) => ConstantObjectSnapshot::String(value.as_str().to_owned()),
            Object::LargeInt(value) => ConstantObjectSnapshot::LargeInt(value.clone()),
            Object::Closure(value) => ConstantObjectSnapshot::Closure((**value).clone()),
            Object::Vector(value) => ConstantObjectSnapshot::Vector(value.elements().to_vec()),
            Object::Array(value) => ConstantObjectSnapshot::Array {
                frozen: value.is_frozen(),
                elements: value.elements().to_vec(),
            },
            Object::Class(_) => ConstantObjectSnapshot::Class,
            Object::Module(value) => ConstantObjectSnapshot::Module(value.id.clone()),
            Object::SelectorPattern(value) => ConstantObjectSnapshot::SelectorPattern(value.pattern.clone()),
            Object::Tuple(_) | Object::TupleSlice(_) | Object::MetadataTuple(_) | Object::Record(_) => ConstantObjectSnapshot::Product,
            Object::Method(value) => ConstantObjectSnapshot::Method(MethodCaptureSnapshot {
                kind: value.kind,
                inherited_alias_target: value.inherited_alias.as_ref().map(|alias| alias.target),
                native_key: vm
                    .typing_registry
                    .method_implementations
                    .get(object)
                    .and_then(|implementation| implementation.key),
                trait_default_key: vm
                    .typing_registry
                    .method_implementations
                    .get(object)
                    .and_then(|implementation| implementation.trait_default),
                module_function_key: vm
                    .typing_registry
                    .method_implementations
                    .get(object)
                    .and_then(|implementation| implementation.module_function),
                signature: value.signature.clone(),
                holder: value.holder,
                visibility: value.visibility,
                access_owner: value.access_owner,
                origin: value.origin,
                contracts: value.contracts.clone(),
                attributes: value.attributes.clone(),
                attributes_frozen: value.attributes_frozen,
                attribute_chain: value.attribute_chain.is_some(),
            }),
            other => ConstantObjectSnapshot::Unsupported(object_kind(other)),
        };

        match snapshot {
            ConstantObjectSnapshot::String(text) => Ok(ConstantRecipeV1::String { text }),
            ConstantObjectSnapshot::LargeInt(value) => {
                let (sign, magnitude) = value.to_bytes_le();
                Ok(ConstantRecipeV1::BigInteger {
                    negative: sign == num_bigint::Sign::Minus,
                    magnitude,
                })
            }
            ConstantObjectSnapshot::Closure(closure) => {
                // A reference to a detached method may be captured before
                // the detached-method sweep. A case-bearing closure must use
                // the exact callable already registered for that closure,
                // not the lexical owner of the referring constant.
                let mut tuple_owners = closure
                    .callable
                    .chunk
                    .send_sites
                    .values()
                    .filter_map(|site| site.tuple_at())
                    .map(|site| site.owner)
                    .chain(closure.callable.chunk.tuple_projection_owner.iter().cloned())
                    .chain(closure.callable.chunk.scalar_argument_owner.as_ref().and_then(|owner| {
                        let stable = telos_semantic::metadata::stable_identity::to_stable_callable(owner);
                        let profile = PrototypeOwnerV1::Callable { callable: stable.clone() };
                        closure
                            .callable
                            .chunk
                            .send_sites
                            .values()
                            .filter_map(|site| site.actual_scalar_candidate())
                            .any(|candidate| super::validate::scalar_candidate_source_eligible(&self.semantic_snapshot, Some(&profile), candidate))
                            .then(|| std::sync::Arc::new(stable))
                    }));
                let tuple_owner = tuple_owners.next();
                if let Some(owner) = tuple_owner.as_ref() {
                    if tuple_owners.any(|other| other != *owner) {
                        return Err(ExecutableCaptureError::Codec("Tuple sites disagree on canonical callable owner".into()));
                    }
                }
                let exact_owner = if let Some(crate::vm::retained_bilateral::BilateralCapture::Factory(factory)) = &closure.bilateral_capture {
                    Some(PrototypeOwnerV1::Callable { callable: (**factory).clone() })
                } else if closure.callable.chunk.tuple_lexical_block {
                    None
                } else if let Some(owner) = tuple_owner {
                    Some(PrototypeOwnerV1::Callable { callable: (*owner).clone() })
                } else if !closure.callable.chunk.case_trait_sites.is_empty()
                    || closure
                        .callable
                        .chunk
                        .code
                        .iter()
                        .any(|op| matches!(op, crate::bytecode::Bytecode::GetTupleSlot { .. }))
                {
                    let mut owners = vm.detached_method_objects.iter().filter(|(_, method)| {
                        matches!(vm.heap.get(**method), Object::Method(method)
                            if matches!(method.kind, crate::method::MethodKind::Closure(template) if template == object))
                    });
                    match (owners.next(), owners.next()) {
                        (Some((callable, _)), None) => Some(PrototypeOwnerV1::Callable {
                            callable: telos_semantic::metadata::stable_identity::to_stable_callable(callable),
                        }),
                        _ => None,
                    }
                } else {
                    None
                };
                let template_owner = if let Some(exact_owner) = exact_owner {
                    exact_owner
                } else {
                    let parent = self
                        .image
                        .prototypes
                        .iter()
                        .position(|prototype| &prototype.owner == owner)
                        .map(|index| PrototypeId(index as u32))
                        .ok_or_else(|| self.unsupported(module, owner, index, "closure without captured parent"))?;
                    let next = self.nested_ordinals.entry(parent.0).or_default();
                    let ordinal = *next;
                    *next = next
                        .checked_add(1)
                        .ok_or_else(|| ExecutableCaptureError::Codec("nested callable ordinal overflow".into()))?;
                    PrototypeOwnerV1::Nested { parent, ordinal }
                };
                let prototype = self.capture_closure(vm, object, template_owner)?;
                let closure_module = vm.heap.module(closure.module).id.clone();
                // Module installation restores the synthetic behavior holder.
                // Nested templates inherit it from the executing parent closure.
                let module_holder = vm.heap.module(closure.module).behavior_class;
                let lexical_class = closure
                    .lexical_class
                    .filter(|class| Some(*class) != module_holder)
                    .map(|class| self.class_reference(vm, class))
                    .transpose()?;
                let super_anchor = closure
                    .super_anchor
                    .filter(|class| Some(*class) != module_holder)
                    .map(|class| self.class_reference(vm, class))
                    .transpose()?;
                Ok(ConstantRecipeV1::ClosureTemplate {
                    prototype,
                    module: to_stable_module(&closure_module),
                    lexical_class,
                    super_anchor,
                })
            }
            ConstantObjectSnapshot::Vector(values) => {
                let elements = values
                    .into_iter()
                    .enumerate()
                    .map(|(element, value)| self.capture_constant(vm, value, module, owner, element))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(ConstantRecipeV1::Vector { elements })
            }
            ConstantObjectSnapshot::Array {
                frozen: true,
                elements: values,
            } => {
                let elements = values
                    .into_iter()
                    .enumerate()
                    .map(|(element, value)| self.capture_constant(vm, value, module, owner, element))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(ConstantRecipeV1::FrozenArray { elements })
            }
            ConstantObjectSnapshot::Array { frozen: false, .. } => Err(self.unsupported(module, owner, index, "mutable array")),
            ConstantObjectSnapshot::Class => {
                let reference = self.class_reference(vm, object)?;
                self.capture_runtime_class(vm, object, &reference)?;
                Ok(ConstantRecipeV1::Class { reference })
            }
            ConstantObjectSnapshot::Module(module) => Ok(ConstantRecipeV1::Module {
                module: to_stable_module(&module),
            }),
            ConstantObjectSnapshot::SelectorPattern(pattern) => Ok(ConstantRecipeV1::SelectorPattern {
                pattern: crate::artifact::project::project_selector_pattern(&pattern),
            }),
            ConstantObjectSnapshot::Product => self.capture_product(vm, object, module, owner),
            ConstantObjectSnapshot::Method(method) => self.capture_method(vm, object, method, module, owner, index),
            ConstantObjectSnapshot::Unsupported(kind) => Err(self.unsupported(module, owner, index, kind)),
        }
    }

    fn capture_product(
        &mut self,
        vm: &mut VM,
        object: ObjRef,
        module: &telos_modules::ModuleId,
        owner: &PrototypeOwnerV1,
    ) -> Result<ConstantRecipeV1, ExecutableCaptureError> {
        if vm.heap.as_metadata_tuple(object).is_some() {
            let positionals = crate::typing::descriptor_materialize::materialize_metadata_tuple_all(vm, object)
                .map_err(|_| self.unsupported(module, owner, 0, "metadata tuple"))?;
            let positionals = positionals
                .iter()
                .copied()
                .enumerate()
                .map(|(index, value)| self.capture_constant(vm, value, module, owner, index))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(ConstantRecipeV1::Tuple {
                positionals,
                labels: Vec::new(),
                labeled_values: Vec::new(),
            });
        }
        if let Some((labels, positionals, labeled_values)) = vm.tuple_view(object).map(|view| {
            (
                view.labels().iter().map(|label| vm.interner.lookup(*label).to_owned()).collect::<Vec<_>>(),
                view.positionals().to_vec(),
                view.labeled_values().to_vec(),
            )
        }) {
            let positionals = positionals
                .iter()
                .copied()
                .enumerate()
                .map(|(index, value)| self.capture_constant(vm, value, module, owner, index))
                .collect::<Result<Vec<_>, _>>()?;
            let labeled_values = labeled_values
                .iter()
                .copied()
                .enumerate()
                .map(|(index, value)| self.capture_constant(vm, value, module, owner, index))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(ConstantRecipeV1::Tuple {
                positionals,
                labels,
                labeled_values,
            });
        }
        if let Some(entries) = vm.record_view(object).map(|view| view.entries()) {
            let mut labels = Vec::with_capacity(entries.len());
            let mut values = Vec::with_capacity(entries.len());
            for (index, (key, value)) in entries.into_iter().enumerate() {
                let label = match key {
                    telos_semantic::field_key::FieldKey::String(value) | telos_semantic::field_key::FieldKey::Symbol(value) => value.to_string(),
                    _ => {
                        return Err(self.unsupported(module, owner, index, "record key outside string/symbol schema"));
                    }
                };
                labels.push(label);
                values.push(self.capture_constant(vm, value, module, owner, index)?);
            }
            return Ok(ConstantRecipeV1::Record { labels, values });
        }
        if let Some((labels, positionals, labeled_values)) = vm.tuple_view(object).map(|view| {
            let labels = view.labels().iter().map(|&label| vm.interner.lookup(label).to_owned()).collect::<Vec<_>>();
            (labels, view.positionals().to_vec(), view.labeled_values().to_vec())
        }) {
            let positionals = positionals
                .into_iter()
                .enumerate()
                .map(|(index, value)| self.capture_constant(vm, value, module, owner, index))
                .collect::<Result<Vec<_>, _>>()?;
            let labeled_values = labeled_values
                .into_iter()
                .enumerate()
                .map(|(index, value)| self.capture_constant(vm, value, module, owner, index))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(ConstantRecipeV1::Pack {
                positionals,
                labels,
                labeled_values,
            });
        }
        Err(self.unsupported(module, owner, 0, "invalid immutable product layout"))
    }

    fn capture_method(
        &mut self,
        vm: &mut VM,
        object: ObjRef,
        method: MethodCaptureSnapshot,
        module: &telos_modules::ModuleId,
        owner: &PrototypeOwnerV1,
        index: usize,
    ) -> Result<ConstantRecipeV1, ExecutableCaptureError> {
        use crate::method::{MemberVisibility, MethodKind};
        use telos_compiler_artifact::executable::constant::{
            ContractRecipeV1, InheritedAliasTargetV1, MethodBodyV1, MethodOriginV1, MethodRecipeV1, VisibilityV1,
        };

        if let Some(recipe) = foreign_canonical_detached_method_recipe(vm, object, self.local_projects.as_ref())? {
            return Ok(recipe);
        }
        if method.attribute_chain || matches!(method.kind, MethodKind::AttributeProvided) {
            self.captured_attribute_methods
                .push((object, module.clone(), matches!(method.kind, MethodKind::AttributeProvided)));
        }

        let body = match method.kind {
            MethodKind::Closure(closure) => {
                let template = self.capture_constant(vm, Value::obj(closure), module, owner, index)?;
                MethodBodyV1::Closure { template }
            }
            MethodKind::Primitive(_) => {
                let anchor = if let Some(key) = method.native_key {
                    self.native_anchor_by_key
                        .get(&key)
                        .copied()
                        .ok_or_else(|| ExecutableCaptureError::MissingNativeAnchor {
                            module: to_stable_module(module),
                            owner: Box::new(owner.clone()),
                            index: u32::try_from(index).unwrap_or(u32::MAX),
                            binding_key: crate::native::primitive_binding_key(key),
                        })?
                } else if let Some(key) = method.trait_default_key {
                    self.trait_default_anchor_by_key
                        .get(&key)
                        .copied()
                        .ok_or_else(|| ExecutableCaptureError::MissingNativeAnchor {
                            module: to_stable_module(module),
                            owner: Box::new(owner.clone()),
                            index: u32::try_from(index).unwrap_or(u32::MAX),
                            binding_key: crate::native::registry::trait_default_binding_key(key),
                        })?
                } else if let Some(key) = method.module_function_key {
                    self.module_function_anchor_by_key
                        .get(&key)
                        .copied()
                        .ok_or_else(|| ExecutableCaptureError::MissingNativeAnchor {
                            module: to_stable_module(module),
                            owner: Box::new(owner.clone()),
                            index: u32::try_from(index).unwrap_or(u32::MAX),
                            binding_key: crate::native::registry::module_function_binding_key(key),
                        })?
                } else {
                    return Err(self.unsupported(module, owner, index, "native method without stable primitive key"));
                };
                MethodBodyV1::Native { anchor }
            }
            MethodKind::ModuleProjection(_) => {
                return Err(self.unsupported(module, owner, index, "module projection method"));
            }
            MethodKind::RouteHead => {
                return Err(self.unsupported(module, owner, index, "runtime typed route head"));
            }
            MethodKind::ProxyStub => {
                return Err(self.unsupported(module, owner, index, "runtime proxy stub"));
            }
            MethodKind::AttributeProvided => MethodBodyV1::AttributeProvided,
            MethodKind::InheritedAlias => {
                let target = method
                    .inherited_alias_target
                    .ok_or_else(|| self.unsupported(module, owner, index, "runtime inherited method alias without target"))?;
                let target = match target {
                    crate::method::InheritedMethodAliasTarget::Direct => InheritedAliasTargetV1::Direct,
                    crate::method::InheritedMethodAliasTarget::RouteArm { parent_rank } => InheritedAliasTargetV1::RouteArm { parent_rank },
                };
                MethodBodyV1::InheritedAlias { target }
            }
        };
        let is_non_module_behavior =
            |class: &crate::heap::ClassId| !vm.module_registry.iter().any(|(_, r)| vm.heap.module(r.object).behavior_class == Some(*class));
        let holder = method
            .holder
            .filter(is_non_module_behavior)
            .map(|class| self.class_reference(vm, class))
            .transpose()?;
        let access_owner = method
            .access_owner
            .filter(is_non_module_behavior)
            .map(|class| self.class_reference(vm, class))
            .transpose()?;
        let origin = MethodOriginV1 {
            module: method
                .origin
                .module
                .map(|origin_obj| match vm.heap.get(origin_obj) {
                    Object::Module(module) => Ok(to_stable_module(&module.id)),
                    _ => Err(self.unsupported(module, owner, index, "method origin is not a module")),
                })
                .transpose()?,
            package: method
                .origin
                .package
                .map(|origin_obj| match vm.heap.get(origin_obj) {
                    Object::Module(module) => Ok(to_stable_module(&module.id)),
                    _ => Err(self.unsupported(module, owner, index, "method package origin is not a module")),
                })
                .transpose()?,
            project: method
                .origin
                .project
                .map(|project| telos_semantic::metadata::stable_identity::to_stable_project(&project)),
        };
        let visibility = match method.visibility {
            MemberVisibility::Public => VisibilityV1::Public,
            MemberVisibility::Private => VisibilityV1::Private,
            MemberVisibility::Protected => VisibilityV1::Protected,
            MemberVisibility::Module => VisibilityV1::Module,
            MemberVisibility::Package => VisibilityV1::Package,
            MemberVisibility::Internal => VisibilityV1::Internal,
        };
        let contracts = method
            .contracts
            .as_ref()
            .map(|entries| {
                entries
                    .iter()
                    .map(|(predicate, value)| {
                        Ok(ContractRecipeV1 {
                            predicate: vm.interner.lookup(*predicate).to_owned(),
                            value: self.capture_constant(vm, *value, module, owner, index)?,
                        })
                    })
                    .collect::<Result<Vec<_>, ExecutableCaptureError>>()
            })
            .transpose()?;
        let attributes = method
            .attributes
            .iter()
            .copied()
            .enumerate()
            .map(|(attribute, value)| self.capture_constant(vm, value, module, owner, attribute))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ConstantRecipeV1::Method {
            recipe: MethodRecipeV1 {
                body,
                signature: crate::artifact::project::project_method_signature(&method.signature, &vm.interner),
                holder,
                access_owner,
                visibility,
                origin,
                contracts,
                attributes,
                attributes_frozen: method.attributes_frozen,
            },
        })
    }

    fn class_reference(
        &mut self,
        vm: &VM,
        class: crate::heap::ClassId,
    ) -> Result<telos_compiler_artifact::executable::constant::StableClassRefV1, ExecutableCaptureError> {
        crate::artifact::project::project_class_reference(vm, class).map_err(|error| ExecutableCaptureError::Codec(error.to_string()))
    }

    fn capture_runtime_class(
        &mut self,
        vm: &VM,
        class: ObjRef,
        reference: &telos_compiler_artifact::executable::constant::StableClassRefV1,
    ) -> Result<(), ExecutableCaptureError> {
        if self.image.classes.iter().any(|row| row.class == *reference)
            || self
                .local_projects
                .as_ref()
                .is_some_and(|local| !local.contains(&reference.declaration.module.project))
        {
            return Ok(());
        }
        let (superclass_id, metaclass_id, fields, field_count, mut immutable_slots, native_repr, is_abstract) = {
            let object = vm.heap.class(class);
            let mut fields = object
                .field_slots
                .iter()
                .map(|(name, slot)| telos_compiler_artifact::executable::module::PortableFieldLayoutV1 {
                    name: vm.interner.lookup(*name).to_owned(),
                    slot: u32::from(*slot),
                })
                .collect::<Vec<_>>();
            fields.sort_by_key(|field| field.slot);
            let mut immutable_slots = object.immutable_instance_slots.iter().map(|slot| u32::from(*slot)).collect::<Vec<_>>();
            immutable_slots.sort_unstable();
            (
                object.superclass,
                object.class,
                fields,
                u32::from(object.field_count),
                immutable_slots,
                object.native_repr,
                object.is_abstract,
            )
        };
        let superclass = superclass_id.map(|class| self.class_reference(vm, class)).transpose()?;
        let metaclass = self.class_reference(vm, metaclass_id)?;
        let policy_class = runtime_class_policy_owner(vm, class, reference);
        let sealed = vm
            .classes
            .iter()
            .any(|(key, owner)| *owner == policy_class && vm.sealed_classes.contains_key(key));
        let is_base = vm.heap.class(policy_class).is_base;

        let key = telos_native_meta::UNIVERSE_BINDINGS
            .iter()
            .find(|binding| vm.universe.classes.resolve(binding.key) == class);
        let allocation = if let Some(binding) = key {
            telos_compiler_artifact::executable::module::PortableClassAllocationV1::Primordial {
                role: format!("universe:{}", binding.key.name()),
            }
        } else {
            telos_compiler_artifact::executable::module::PortableClassAllocationV1::SourceDeclared
        };
        self.image.classes.push(telos_compiler_artifact::executable::module::PortableClassRecipeV2 {
            class: reference.clone(),
            allocation,
            superclass,
            metaclass: Some(metaclass.clone()),
            fields,
            field_count,
            immutable_slots: std::mem::take(&mut immutable_slots),
            native_repr,
            sealed,
            // Abstractness belongs to the instance side only; the class object is
            // never abstract (validate.rs: "abstractness kept off the class object").
            is_abstract: is_abstract && reference.side == telos_type_meta::identity::StableDispatchSide::Instance,
            is_base,
        });
        if let Some(binding) = key {
            self.image.primordial_roles.push(PrimordialRoleV1 {
                role: format!("universe:{}", binding.key.name()),
                class: reference.clone(),
            });
        }
        if let Some(superclass_id) = superclass_id {
            let reference = self.class_reference(vm, superclass_id)?;
            self.capture_runtime_class(vm, superclass_id, &reference)?;
        }
        let reference = self.class_reference(vm, metaclass_id)?;
        self.capture_runtime_class(vm, metaclass_id, &reference)?;
        Ok(())
    }

    fn unsupported(&self, module: &telos_modules::ModuleId, owner: &PrototypeOwnerV1, index: usize, object_kind: &'static str) -> ExecutableCaptureError {
        ExecutableCaptureError::UnsupportedConstant {
            module: to_stable_module(module),
            owner: Box::new(owner.clone()),
            index: u32::try_from(index).unwrap_or(u32::MAX),
            object_kind,
        }
    }

    fn root(&mut self, vm: &mut VM, object: ObjRef) {
        if self.root_depth.is_none() {
            self.root_depth = Some(vm.temp_root_depth());
        }
        if self.rooted_objects.insert(object) {
            vm.push_temp_root(Value::obj(object));
        }
    }

    #[allow(unused)]
    pub(crate) fn finish(&mut self, vm: &mut VM, canonical: &dyn CaptureSource) -> Result<ExecutableImageV1, ExecutableCaptureError> {
        let (image, attributes) = self.finish_with_attributes(vm, canonical)?;
        if attributes.is_some() {
            return Err(ExecutableCaptureError::Codec(
                "executable attribute section must be transported by an Attributes container section".into(),
            ));
        }
        Ok(image)
    }

    pub(crate) fn finish_with_attributes(
        &mut self,
        vm: &mut VM,
        canonical: &dyn CaptureSource,
    ) -> Result<
        (
            ExecutableImageV1,
            Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>,
        ),
        ExecutableCaptureError,
    > {
        if let Some(error) = self.failure.take() {
            self.release_roots(vm);
            return Err(error);
        }

        if let Err(error) = self.complete_native_owner_class_recipes(vm) {
            self.release_roots(vm);
            return Err(error);
        }

        let mut missing = canonical
            .owned_modules()
            .iter()
            .map(to_stable_module)
            .filter(|module| !self.captured_modules.contains(module))
            .collect::<Vec<_>>();
        missing.sort();
        if let Some(module) = missing.into_iter().next() {
            self.release_roots(vm);
            return Err(ExecutableCaptureError::ModuleCoverage(module));
        }
        let constant_remap = match super::canonicalize::canonicalize_graph_ids(&mut self.image) {
            Ok(remap) => remap,
            Err(error) => {
                self.release_roots(vm);
                return Err(ExecutableCaptureError::Codec(error));
            }
        };
        let attributes = match self.project_executable_attribute_section(vm, canonical, &constant_remap) {
            Ok(section) => section,
            Err(error) => {
                self.release_roots(vm);
                return Err(error);
            }
        };
        self.image.modules.sort_by(|left, right| left.identity.cmp(&right.identity));
        self.image.bootstrap.deferred_modules.sort();
        self.image.bootstrap.required_declarations.sort();
        self.image
            .classes
            .sort_by(|left, right| (&left.class.declaration, left.class.side).cmp(&(&right.class.declaration, right.class.side)));
        self.image.primordial_roles.sort_by(|left, right| left.role.cmp(&right.role));
        self.image.bootstrap.native_runtime_roles = self.image.primordial_roles.iter().map(|role| role.role.clone()).collect();
        self.image.detached_methods.sort_by(|left, right| left.callable.cmp(&right.callable));
        // Each format extension selects the schema that carries all emitted products.
        let trait_call_selectors = self.image.requires_executable_schema_v53();
        let packed = self.image.requires_executable_schema_v52();
        self.image.compatibility = if trait_call_selectors || packed || self.image.requires_executable_schema_v51() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            let version = if trait_call_selectors {
                ExecutableCompatibilityV1::current_v53
            } else if packed {
                ExecutableCompatibilityV1::current_v52
            } else {
                ExecutableCompatibilityV1::current_v51
            };
            version(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v50() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v50(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v49() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v49(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v48() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v48(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v47() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v47(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v46() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v46(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v44() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v45(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v43() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v43(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v42() {
            for site in self.image.prototypes.iter_mut().flat_map(|p| &mut p.send_sites) {
                if let Some(at) = &mut site.tuple_at {
                    at.literal_bits = 0;
                }
            }
            ExecutableCompatibilityV1::current_v42(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v41() {
            ExecutableCompatibilityV1::current_v41(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v40() {
            ExecutableCompatibilityV1::current_v40(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v39() {
            ExecutableCompatibilityV1::current_v39(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v38() {
            ExecutableCompatibilityV1::current_v38(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v37() {
            ExecutableCompatibilityV1::current_v37(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v36() {
            ExecutableCompatibilityV1::current_v36(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v35() {
            ExecutableCompatibilityV1::current_v35(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v34() {
            ExecutableCompatibilityV1::current_v34(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v33() {
            ExecutableCompatibilityV1::current_v33(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v32() {
            ExecutableCompatibilityV1::current_v32(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v31() {
            ExecutableCompatibilityV1::current_v31(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v30() {
            ExecutableCompatibilityV1::current_v30(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v29() {
            ExecutableCompatibilityV1::current_v29(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v28() {
            ExecutableCompatibilityV1::current_v28(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v27() {
            ExecutableCompatibilityV1::current_v27(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v26() {
            ExecutableCompatibilityV1::current_v26(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v25() {
            ExecutableCompatibilityV1::current_v25(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v24() {
            ExecutableCompatibilityV1::current_v24(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v23() {
            ExecutableCompatibilityV1::current_v23(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v22() {
            ExecutableCompatibilityV1::current_v22(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v21() {
            ExecutableCompatibilityV1::current_v21(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v20() {
            ExecutableCompatibilityV1::current_v20(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v19() {
            ExecutableCompatibilityV1::current_v19(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v18() {
            ExecutableCompatibilityV1::current_v18(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v17() {
            ExecutableCompatibilityV1::current_v17(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v16() {
            ExecutableCompatibilityV1::current_v16(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v15() {
            ExecutableCompatibilityV1::current_v15(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v14() {
            ExecutableCompatibilityV1::current_v14(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v13() {
            ExecutableCompatibilityV1::current_v13(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v12() {
            ExecutableCompatibilityV1::current_v12(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v11() {
            ExecutableCompatibilityV1::current_v11(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v10() {
            ExecutableCompatibilityV1::current_v10(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v9() {
            ExecutableCompatibilityV1::current_v9(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v8() {
            ExecutableCompatibilityV1::current_v8(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else if self.image.requires_executable_schema_v6() || self.image.prototypes.iter().any(|prototype| !prototype.send_sites.is_empty()) {
            ExecutableCompatibilityV1::current_v7(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        } else {
            ExecutableCompatibilityV1::current_v5(CompilationProfileV1::Debug, &self.image.native_anchors, &self.image.primordial_roles)
        }
        .map_err(|error| ExecutableCaptureError::Codec(error.to_string()))?;
        self.release_roots(vm);
        Ok((self.image.clone(), attributes))
    }

    fn project_executable_attribute_section(
        &self,
        vm: &VM,
        canonical: &dyn CaptureSource,
        constant_remap: &[ConstantId],
    ) -> Result<Option<telos_compiler_artifact::attribute::PortableExecutableAttributeSectionV1>, ExecutableCaptureError> {
        use telos_compiler_artifact::attribute::*;
        use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context, to_stable_declaration_with_context};

        let mut hidden_layouts = self.captured_hidden_layouts.clone();
        hidden_layouts.sort_by(|left, right| (&left.class.declaration, left.class.side).cmp(&(&right.class.declaration, right.class.side)));

        let mut projector = super::semantic::SemanticPoolProjector::new(vm, &self.semantic_snapshot, &[]);
        let identity = StableIdentityContext::new(&canonical.compiled().project_universe);
        let map_proj = |err: super::semantic::SemanticProjectionError| {
            ExecutableCaptureError::Codec(format!("executable attribute projection ({}): {}", err.family, err.reason))
        };

        let mut method_chains = Vec::with_capacity(self.captured_attribute_methods.len());
        for &(method_obj, ref module_id, is_provided) in &self.captured_attribute_methods {
            let Some(&old_const) = self.constant_by_object.get(&method_obj) else {
                continue;
            };
            let new_const = constant_remap
                .get(old_const.0 as usize)
                .copied()
                .ok_or_else(|| ExecutableCaptureError::Codec("attribute method constant id out of range after canonicalization".into()))?;
            let stable_callable = if let Some(callable_ref) = vm.typing_registry.method_semantics.get(method_obj) {
                let loaded = vm
                    .typing_registry
                    .get_pool(callable_ref.pool)
                    .ok_or_else(|| ExecutableCaptureError::Codec("attribute method missing metadata pool".into()))?;
                loaded
                    .bundle
                    .callables
                    .get(callable_ref.record.0 as usize)
                    .map(|c| c.callable.clone())
                    .ok_or_else(|| ExecutableCaptureError::Codec("attribute method callable record out of range".into()))?
            } else if let Some(chain) = vm.heap.method(method_obj).attribute_chain.as_ref() {
                let target = match chain {
                    crate::method::MethodAttributeChain::Pending(spec) => &spec.target,
                    crate::method::MethodAttributeChain::Ready(ready) => &ready.target,
                };
                to_stable_callable_with_context(target, &identity)
            } else {
                return Err(ExecutableCaptureError::Codec("attribute method missing semantic callable identity".into()));
            };
            let module_obj = vm
                .module_registry
                .get(module_id)
                .map(|r| r.object)
                .ok_or_else(|| ExecutableCaptureError::Codec("attribute method owning module not loaded".into()))?;
            let lowering = vm
                .heap
                .module(module_obj)
                .lowering
                .as_ref()
                .ok_or_else(|| ExecutableCaptureError::Codec("attribute method owning module missing lowering semantics".into()))?;
            let chain_spec = lowering
                .attribute_chains
                .iter()
                .chain(lowering.attribute_publication_chains.iter().map(|((_, c), s)| (c, s)))
                .find(|(cid, _)| to_stable_callable_with_context(cid, &identity) == stable_callable)
                .map(|(_, spec)| spec)
                .ok_or_else(|| ExecutableCaptureError::Codec(format!("missing AttributeExecutableChainLoweringSpec for `{}`", stable_callable.selector)))?;
            let chain = project_attribute_chain(chain_spec, &mut projector, &identity).map_err(map_proj)?;
            method_chains.push(PortableMethodAttributeChainEntryV1 {
                constant_id: new_const.0,
                callable: stable_callable,
                body_kind: if is_provided {
                    PortableAttributeMethodBodyKindV1::AttributeProvided
                } else {
                    PortableAttributeMethodBodyKindV1::Existing
                },
                chain,
            });
        }
        method_chains.sort_by_key(|entry| entry.constant_id);

        let mut owned_modules = canonical.owned_modules();
        owned_modules.sort_by_key(to_stable_module);

        let mut representations = Vec::new();
        let mut registrations = Vec::new();
        let mut reflections = Vec::new();

        for module_id in owned_modules {
            let Some(module_record) = vm.module_registry.get(&module_id) else {
                continue;
            };
            let Some(lowering) = vm.heap.module(module_record.object).lowering.as_ref() else {
                continue;
            };
            let stable_module = to_stable_module(&module_id);
            if !lowering.attribute_representations.is_empty() {
                let mut specs = Vec::with_capacity(lowering.attribute_representations.len());
                for spec in lowering.attribute_representations.values() {
                    specs.push(project_attribute_representation(spec, &mut projector, &identity).map_err(map_proj)?);
                }
                representations.push(PortableModuleAttributeRepresentationsV1 {
                    module: stable_module.clone(),
                    specs,
                });
            }
            if !lowering.attribute_registrations.is_empty() {
                let mut specs = Vec::with_capacity(lowering.attribute_registrations.len());
                for spec in lowering.attribute_registrations.iter() {
                    specs.push(project_attribute_registration(spec, &mut projector, &identity).map_err(map_proj)?);
                }
                registrations.push(PortableModuleAttributeRegistrationsV1 {
                    module: stable_module.clone(),
                    specs,
                });
            }
            if !lowering.declaration_reflections.is_empty() {
                let mut declarations = Vec::with_capacity(lowering.declaration_reflections.len());
                for spec in lowering.declaration_reflections.values() {
                    declarations.push(project_declaration_reflection(spec, &mut projector, &identity, &to_stable_declaration_with_context).map_err(map_proj)?);
                }
                reflections.push(PortableModuleDeclarationReflectionsV1 {
                    module: stable_module,
                    declarations,
                });
            }
        }

        if hidden_layouts.is_empty() && method_chains.is_empty() && representations.is_empty() && registrations.is_empty() && reflections.is_empty() {
            return Ok(None);
        }

        let mut section = PortableExecutableAttributeSectionV1 {
            semantic_pool: empty_semantic_pool(),
            hidden_layouts,
            method_chains,
            representations,
            registrations,
            reflections,
        };
        projector.finish_attributes(&mut section).map_err(map_proj)?;
        Ok(Some(section))
    }

    fn complete_native_owner_class_recipes(&mut self, vm: &VM) -> Result<(), ExecutableCaptureError> {
        // Only class descriptors require allocation recipes. Preserve the
        // sorted anchor order when filtering out detached defaults and functions.
        let mut class_anchors = self.native_anchor_by_key.values().copied().collect::<Vec<_>>();
        class_anchors.sort_unstable_by_key(|id| id.0);
        for id in class_anchors {
            let anchor = &self.image.native_anchors[id.0 as usize];
            let binding_key = anchor.binding_key.clone();
            let owner = anchor.owner.clone();
            let instance_owner = telos_compiler_artifact::executable::constant::StableClassRefV1 {
                declaration: owner.declaration.clone(),
                side: telos_type_meta::identity::StableDispatchSide::Instance,
            };
            if self.image.classes.iter().any(|recipe| recipe.class == owner) && self.image.classes.iter().any(|recipe| recipe.class == instance_owner) {
                continue;
            }
            let class = vm
                .typing_registry
                .resolve_nominal(&owner.declaration)
                .or_else(|| {
                    vm.classes
                        .values()
                        .copied()
                        .find(|class| self.class_reference(vm, *class).is_ok_and(|reference| reference == instance_owner))
                })
                .ok_or_else(|| ExecutableCaptureError::Codec(format!("native anchor {binding_key} owner class was not materialized by canonical modules")))?;
            let resolved = self.class_reference(vm, class)?;
            if resolved != instance_owner {
                return Err(ExecutableCaptureError::Codec(format!(
                    "native anchor {binding_key} owner resolved to a different stable class identity"
                )));
            }
            self.capture_runtime_class(vm, class, &instance_owner)?;
        }
        Ok(())
    }

    pub(crate) fn release_roots(&mut self, vm: &mut VM) {
        if let Some(depth) = self.root_depth.take() {
            vm.truncate_temp_roots(depth);
        }
        self.rooted_objects.clear();
    }
}

fn runtime_class_policy_owner(
    vm: &VM,
    class: crate::heap::ClassId,
    reference: &telos_compiler_artifact::executable::constant::StableClassRefV1,
) -> crate::heap::ClassId {
    use telos_type_meta::identity::StableDispatchSide;

    if reference.side == StableDispatchSide::Instance {
        return class;
    }
    // The exact owner of a metaclass is the instance class whose `.class` is it.
    // Prefer that over name or declaration lookup so both rows of a pair share
    // one policy owner (sealed/base/abstract) even for primordial Universe classes.
    if let Some(owner) = vm
        .classes
        .values()
        .copied()
        .find(|candidate| *candidate != class && vm.heap.class(*candidate).class == class)
    {
        return owner;
    }
    if let Some(instance) = vm.typing_registry.resolve_nominal(&reference.declaration) {
        return instance;
    }
    let Some(metaclass_key) = vm.classes.iter().find_map(|(key, candidate)| (*candidate == class).then_some(*key)) else {
        return class;
    };
    let Some(instance_name) = vm.interner.lookup(metaclass_key.name).strip_suffix(".class") else {
        return class;
    };
    vm.classes
        .iter()
        .find_map(|(key, candidate)| (key.module == metaclass_key.module && vm.interner.lookup(key.name) == instance_name).then_some(*candidate))
        .unwrap_or(class)
}

/// Produces a stable reference only when `object` is the actual canonical
/// detached-method object registered for its callable identity. It compares
/// `ObjRef` identity directly; equivalent method metadata is not sufficient.
/// The owner must also belong to a project outside this executable's local
/// project set. An absent mapping remains eligible for ordinary by-value
/// capture, preserving local and unbounded Universe ownership.
fn foreign_canonical_detached_method_recipe(
    vm: &VM,
    object: ObjRef,
    local_projects: Option<&BTreeSet<telos_type_meta::identity::StableProjectRef>>,
) -> Result<Option<ConstantRecipeV1>, ExecutableCaptureError> {
    let Some(local_projects) = local_projects else {
        return Ok(None);
    };
    let mut matches = vm
        .detached_method_objects
        .iter()
        .filter_map(|(callable, canonical)| (*canonical == object).then_some(callable));
    let Some(callable) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(ExecutableCaptureError::AmbiguousCanonicalDetachedMethod { object });
    }
    let stable = telos_semantic::metadata::stable_identity::to_stable_callable(callable);
    let owner_project = match &stable.owner {
        telos_type_meta::identity::StableCallableOwnerRef::Declaration(declaration) => &declaration.module.project,
        telos_type_meta::identity::StableCallableOwnerRef::Variant(variant) => &variant.owner.module.project,
        telos_type_meta::identity::StableCallableOwnerRef::Conformance(implementation) => &implementation.module.project,
    };
    Ok((!local_projects.contains(owner_project)).then_some(ConstantRecipeV1::DetachedMethodRef { callable: stable }))
}

fn portable_attribute_application_id(
    id: &telos_semantic::attribute_analysis::AttributeApplicationId,
    projects: &telos_modules::ProjectUniverse,
) -> telos_compiler_artifact::attribute::PortableAttributeApplicationIdV1 {
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects);
    telos_semantic::artifact::attribute_export::export_application_id(id, &identity)
}

fn portable_span_v1(range: telos_common::range::SourceRange) -> telos_compiler_artifact::module_world::SpanV1 {
    telos_compiler_artifact::module_world::SpanV1 {
        start: u64::try_from(range.start).unwrap_or(u64::MAX),
        end: u64::try_from(range.end).unwrap_or(u64::MAX),
    }
}

fn project_executable_call_evidence(
    evidence: &crate::modules::semantic_lowering::AttributeCallEvidenceLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableExecutableCallEvidenceV1> {
    use telos_compiler_artifact::attribute::{PortableExecutableCallEvidenceV1, PortableExecutableConformanceBindingV1, PortableExecutableTypeBindingV1};
    use telos_semantic::metadata::stable_identity::to_stable_declaration_with_context;

    let mut type_bindings = Vec::with_capacity(evidence.type_bindings.len());
    for (parameter, recipe) in evidence.type_bindings.iter() {
        type_bindings.push(PortableExecutableTypeBindingV1 {
            parameter: super::semantic::portable_type_parameter(parameter),
            recipe: projector.runtime_type_recipe(*recipe)?,
        });
    }
    let mut conformance_slots = Vec::with_capacity(evidence.conformance_slots.len());
    for slot in evidence.conformance_slots.iter() {
        let mut trait_args = Vec::with_capacity(slot.trait_args.len());
        for &arg in slot.trait_args.iter() {
            trait_args.push(projector.runtime_type_recipe(arg)?);
        }
        conformance_slots.push(PortableExecutableConformanceBindingV1 {
            trait_owner: to_stable_declaration_with_context(&slot.trait_owner, identity),
            trait_args,
            slot_recipe: projector.conformance_slot(&slot.slot_recipe)?,
        });
    }
    Ok(PortableExecutableCallEvidenceV1 {
        type_bindings,
        conformance_slots,
    })
}

fn project_attribute_witness(
    witness: &crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableProtocolWitnessSpecV1> {
    Ok(telos_compiler_artifact::attribute::PortableProtocolWitnessSpecV1 {
        requirement_owner: telos_semantic::metadata::stable_identity::to_stable_declaration(&witness.requirement.owner),
        requirement_selector: witness.requirement.selector.encode(),
        requirement_side: match witness.requirement.side {
            telos_semantic::identity::DispatchSide::Instance => 0,
            telos_semantic::identity::DispatchSide::Class => 1,
        },
        recipe: projector.conformance_slot(&witness.recipe)?,
    })
}

fn project_materialization_descriptor(
    desc: &telos_semantic::materialization::MaterializationDescriptor,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableMaterializationDescriptorV1> {
    use telos_compiler_artifact::attribute::{
        PortableDeferredStructuralKindV1, PortableMaterializationDescriptorV1 as P, PortableMaterializationLabeledEntryV1,
        PortableMaterializationRecordEntryV1, PortableSequenceKindV1,
    };
    use telos_semantic::materialization::{DeferredStructuralKind, MaterializationDescriptor as M, SequenceMaterializationKind};

    let seq_kind = |k: SequenceMaterializationKind| match k {
        SequenceMaterializationKind::Vector => PortableSequenceKindV1::Vector,
        SequenceMaterializationKind::FrozenArray => PortableSequenceKindV1::FrozenArray,
    };
    Ok(match desc {
        M::Unit => P::Unit,
        M::Bool(v) => P::Bool { value: *v },
        M::Char(c) => P::Char { scalar: u32::from(*c) },
        M::Int(n) => P::Int { decimal: n.to_string() },
        M::Float(f) => P::Float { bits: f.bits() },
        // Range constants use the semantic static-value graph. The separate
        // attribute descriptor schema does not yet admit this native value.
        M::Range(_) => {
            return Err(super::semantic::SemanticProjectionError {
                family: "attribute static Range",
                reason: "native Range is not admitted in attribute configuration descriptors".into(),
            });
        }
        M::String(s) => P::String { text: s.to_string() },
        M::Symbol(s) => P::Symbol { text: s.to_string() },
        M::Sequence { kind, elements } => P::Sequence {
            kind: seq_kind(*kind),
            elements: elements
                .iter()
                .map(|e| project_materialization_descriptor(e, identity))
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        M::LabeledTuple { .. } => {
            return Err(super::semantic::SemanticProjectionError {
                family: "attribute static Tuple",
                reason: "labeled Tuple requires an explicit attribute descriptor wire profile".into(),
            });
        }
        M::Tuple(elements) => P::Tuple {
            elements: elements
                .iter()
                .map(|e| project_materialization_descriptor(e, identity))
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        M::Record(entries) => P::Record {
            entries: entries
                .iter()
                .map(|(k, v)| {
                    Ok(PortableMaterializationRecordEntryV1 {
                        key: super::semantic::portable_field_key(k),
                        value: project_materialization_descriptor(v, identity)?,
                    })
                })
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        M::Pack { positionals, labeled } => P::Pack {
            positionals: positionals
                .iter()
                .map(|e| project_materialization_descriptor(e, identity))
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
            labeled: labeled
                .iter()
                .map(|(l, v)| {
                    Ok(PortableMaterializationLabeledEntryV1 {
                        label: l.to_string(),
                        value: project_materialization_descriptor(v, identity)?,
                    })
                })
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        M::NullaryVariant(v) => P::NullaryVariant {
            variant: telos_semantic::metadata::stable_identity::to_stable_variant_with_context(v, identity),
        },
        M::Variant { variant, payload } => P::Variant {
            variant: telos_semantic::metadata::stable_identity::to_stable_variant_with_context(variant, identity),
            payload: payload
                .iter()
                .map(|e| project_materialization_descriptor(e, identity))
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        M::DeferredStructural(kind) => P::DeferredStructural {
            kind: match kind {
                DeferredStructuralKind::Tuple => PortableDeferredStructuralKindV1::Tuple,
                DeferredStructuralKind::Sequence => PortableDeferredStructuralKindV1::Sequence,
                DeferredStructuralKind::Record => PortableDeferredStructuralKindV1::Record,
                DeferredStructuralKind::Data => PortableDeferredStructuralKindV1::Data,
                DeferredStructuralKind::Variant => PortableDeferredStructuralKindV1::Variant,
                DeferredStructuralKind::Pack => PortableDeferredStructuralKindV1::Pack,
                DeferredStructuralKind::Type => PortableDeferredStructuralKindV1::Type,
            },
        },
        M::Unsupported(reason) => P::Unsupported { reason: reason.clone() },
    })
}

fn project_static_descriptor(
    desc: &crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableStaticDescriptorV1> {
    use crate::modules::semantic_lowering::StaticConstantRuntimeDescriptor as S;
    use telos_compiler_artifact::attribute::{
        PortableSequenceKindV1, PortableStaticDescriptorLabeledEntryV1, PortableStaticDescriptorRecordEntryV1, PortableStaticDescriptorV1 as P,
    };
    use telos_semantic::materialization::SequenceMaterializationKind;

    let seq_kind = |k: SequenceMaterializationKind| match k {
        SequenceMaterializationKind::Vector => PortableSequenceKindV1::Vector,
        SequenceMaterializationKind::FrozenArray => PortableSequenceKindV1::FrozenArray,
    };
    Ok(match desc {
        S::Materialized(m) => P::Materialized {
            descriptor: project_materialization_descriptor(m, identity)?,
        },
        S::Sequence { kind, elements } => P::Sequence {
            kind: seq_kind(*kind),
            elements: elements
                .iter()
                .map(|e| project_static_descriptor(e, projector, identity))
                .collect::<Result<Vec<_>, _>>()?,
        },
        S::LabeledTuple { .. } => {
            return Err(super::semantic::SemanticProjectionError {
                family: "attribute static Tuple",
                reason: "labeled Tuple requires an explicit attribute descriptor wire profile".into(),
            });
        }
        S::Tuple(elements) => P::Tuple {
            elements: elements
                .iter()
                .map(|e| project_static_descriptor(e, projector, identity))
                .collect::<Result<Vec<_>, _>>()?,
        },
        S::Record(entries) => P::Record {
            entries: entries
                .iter()
                .map(|(k, v)| {
                    Ok(PortableStaticDescriptorRecordEntryV1 {
                        key: super::semantic::portable_field_key(k),
                        value: project_static_descriptor(v, projector, identity)?,
                    })
                })
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        S::Pack { positionals, labeled } => P::Pack {
            positionals: positionals
                .iter()
                .map(|e| project_static_descriptor(e, projector, identity))
                .collect::<Result<Vec<_>, _>>()?,
            labeled: labeled
                .iter()
                .map(|(l, v)| {
                    Ok(PortableStaticDescriptorLabeledEntryV1 {
                        label: l.to_string(),
                        value: project_static_descriptor(v, projector, identity)?,
                    })
                })
                .collect::<super::semantic::ProjectionResult<Vec<_>>>()?,
        },
        S::Variant { variant, payload } => P::Variant {
            variant: telos_semantic::metadata::stable_identity::to_stable_variant_with_context(variant, identity),
            payload: payload
                .iter()
                .map(|e| project_static_descriptor(e, projector, identity))
                .collect::<Result<Vec<_>, _>>()?,
        },
        S::Data { construction, components } => P::Data {
            construction: projector.data_construction(construction)?,
            components: components
                .iter()
                .map(|e| project_static_descriptor(e, projector, identity))
                .collect::<Result<Vec<_>, _>>()?,
        },
        S::BoundFamily { .. } => {
            return Err(super::semantic::SemanticProjectionError {
                family: "attribute static Family",
                reason: "identity-bearing Family is not an attribute configuration descriptor".into(),
            });
        }
        S::LayoutSlot {
            application,
            key,
            dynamic_type,
        } => P::LayoutSlot {
            application: telos_semantic::artifact::attribute_export::export_application_id(application, identity),
            key: key.to_string(),
            dynamic_type: dynamic_type
                .map(|r| projector.runtime_type_recipe(crate::typing::RuntimeTypeRecipe::Closed(r)))
                .transpose()?,
        },
        S::TypeValue { recipe, certify_test } => P::TypeValue {
            recipe: projector.runtime_type_recipe(*recipe)?,
            certify_test: *certify_test,
        },
    })
}

fn project_attribute_chain(
    spec: &crate::modules::semantic_lowering::AttributeExecutableChainLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableAttributeExecutableChainV1> {
    use crate::compiler::attribute_plan::MediationTier;
    use crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec;
    use telos_compiler_artifact::attribute::*;

    let mut mediators = Vec::with_capacity(spec.mediators.len());
    for med in spec.mediators.iter() {
        mediators.push(PortableAttributeMediatorSpecV1 {
            application: telos_semantic::artifact::attribute_export::export_application_id(&med.application, identity),
            range: portable_span_v1(med.range),
            tier: match med.tier {
                MediationTier::Implementation => PortableMediationTierV1::Implementation,
                MediationTier::Dynamic => PortableMediationTierV1::Dynamic,
            },
            frame: telos_semantic::artifact::attribute_export::export_wrapper_frame(med.frame),
            value: project_static_descriptor(&med.value, projector, identity)?,
            evidence: project_executable_call_evidence(&med.evidence, projector, identity)?,
            witness: project_attribute_witness(&med.witness, projector)?,
        });
    }
    let body = match &spec.body {
        AttributeChainBodyLoweringSpec::Declared => PortableAttributeChainBodySpecV1::Declared,
        AttributeChainBodyLoweringSpec::Provided {
            application,
            range,
            frame,
            body,
            evidence,
            witness,
        } => PortableAttributeChainBodySpecV1::Provided {
            application: telos_semantic::artifact::attribute_export::export_application_id(application, identity),
            range: portable_span_v1(*range),
            frame: telos_semantic::artifact::attribute_export::export_wrapper_frame(*frame),
            body: project_static_descriptor(body, projector, identity)?,
            evidence: project_executable_call_evidence(evidence, projector, identity)?,
            witness: project_attribute_witness(witness, projector)?,
        },
    };
    let mut forward_recipes = Vec::with_capacity(spec.forward_recipes.len());
    for (callable_ref, recipes) in spec.forward_recipes.iter() {
        let mut portable_recipes = Vec::with_capacity(recipes.len());
        for recipe in recipes.iter() {
            let environment = projector.ensure_call_environment(&recipe.environment)?;
            let receiver = recipe.receiver.as_ref().map(|recv| PortableAttributeForwardReceiverV1 {
                declaration: recv.declaration.clone(),
                parameters: recv.parameters.iter().map(super::semantic::portable_type_parameter).collect(),
                matches_initiating: recv.matches_initiating,
                evidence: recv
                    .evidence
                    .iter()
                    .map(|evidence| {
                        evidence.map(|evidence| match evidence {
                            crate::modules::semantic_lowering::AttributeForwardEvidence::Initiating(slot) => {
                                PortableAttributeForwardEvidenceV1::Initiating { slot }
                            }
                            crate::modules::semantic_lowering::AttributeForwardEvidence::Receiver(slot) => {
                                PortableAttributeForwardEvidenceV1::Receiver { slot }
                            }
                        })
                    })
                    .collect(),
            });
            portable_recipes.push(PortableAttributeForwardRecipeV1 { environment, receiver });
        }
        forward_recipes.push(PortableAttributeForwardTargetRecipesV1 {
            target: callable_ref.clone(),
            recipes: portable_recipes,
        });
    }
    Ok(PortableAttributeExecutableChainV1 {
        target: telos_semantic::metadata::stable_identity::to_stable_callable_with_context(&spec.target, identity),
        rest_arm_pack: spec.rest_arm_pack.map(|r| projector.runtime_type_recipe(r)).transpose()?,
        mediators,
        body,
        forward_recipes,
    })
}

fn project_attribute_representation(
    spec: &crate::modules::semantic_lowering::AttributeRepresentationLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableAttributeRepresentationSpecV1> {
    Ok(telos_compiler_artifact::attribute::PortableAttributeRepresentationSpecV1 {
        application: telos_semantic::artifact::attribute_export::export_application_id(&spec.application, identity),
        range: portable_span_v1(spec.range),
        storage: telos_semantic::artifact::attribute_export::export_storage_id(&spec.storage, identity),
        representation: project_static_descriptor(&spec.representation, projector, identity)?,
        evidence: project_executable_call_evidence(&spec.evidence, projector, identity)?,
        physical_type: projector.runtime_type_recipe(spec.physical_type)?,
        initialize_witness: project_attribute_witness(&spec.initialize_witness, projector)?,
        read_witness: project_attribute_witness(&spec.read_witness, projector)?,
        write_witness: project_attribute_witness(&spec.write_witness, projector)?,
    })
}

fn project_attribute_registration(
    spec: &crate::modules::semantic_lowering::AttributeRegistrationLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableAttributeRegistrationSpecV1> {
    Ok(telos_compiler_artifact::attribute::PortableAttributeRegistrationSpecV1 {
        application: telos_semantic::artifact::attribute_export::export_application_id(&spec.application, identity),
        target: telos_semantic::metadata::stable_identity::to_stable_callable_with_context(&spec.target, identity),
        key: project_static_descriptor(&spec.key, projector, identity)?,
        metadata: project_static_descriptor(&spec.metadata, projector, identity)?,
        evidence: project_executable_call_evidence(&spec.evidence, projector, identity)?,
    })
}

fn project_reflection_apps(
    apps: &[crate::modules::semantic_lowering::AttributeApplicationReflectionLoweringSpec],
) -> Vec<telos_compiler_artifact::attribute::PortableAttributeApplicationReflectionSpecV1> {
    apps.iter()
        .map(|app| telos_compiler_artifact::attribute::PortableAttributeApplicationReflectionSpecV1 {
            source_ordinal: app.source_ordinal,
            stage: match app.stage {
                telos_semantic::attribute_publication::AttributeStageKind::Static => telos_compiler_artifact::attribute::PortableAttributeStageKindV1::Static,
                telos_semantic::attribute_publication::AttributeStageKind::RuntimeRetained => {
                    telos_compiler_artifact::attribute::PortableAttributeStageKindV1::RuntimeRetained
                }
            },
            effects: app
                .effects
                .iter()
                .map(|eff| telos_semantic::artifact::attribute_export::export_effect_kind(*eff))
                .collect(),
        })
        .collect()
}

fn project_declaration_reflection(
    spec: &crate::modules::semantic_lowering::DeclarationReflectionLoweringSpec,
    projector: &mut super::semantic::SemanticPoolProjector<'_>,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    to_decl: &dyn Fn(
        &telos_semantic::identity::DeclarationId,
        &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    ) -> telos_type_meta::identity::StableDeclarationRef,
) -> super::semantic::ProjectionResult<telos_compiler_artifact::attribute::PortableDeclarationReflectionSpecV1> {
    use telos_compiler_artifact::attribute::*;

    let visibility_u8 = |vis: telos_common::modifier::Visibility| -> u8 {
        match vis {
            telos_common::modifier::Visibility::Public => 0,
            telos_common::modifier::Visibility::Private => 1,
            telos_common::modifier::Visibility::Protected => 2,
            telos_common::modifier::Visibility::Module => 3,
            telos_common::modifier::Visibility::Package => 4,
            telos_common::modifier::Visibility::Internal => 5,
        }
    };
    let mut storage_members = Vec::with_capacity(spec.storage_members.len());
    for member in spec.storage_members.iter() {
        storage_members.push(PortableStorageMemberReflectionSpecV1 {
            source_index: member.source_index,
            name: member.name.to_string(),
            is_property: member.is_property,
            is_mutable: member.is_mutable,
            visibility: visibility_u8(member.visibility),
            logical_type: member.logical_type.map(|r| projector.runtime_type_recipe(r)).transpose()?,
            applications: project_reflection_apps(&member.applications),
        });
    }
    let project_components = |comps: &[crate::modules::semantic_lowering::DataComponentReflectionLoweringSpec],
                              projector: &mut super::semantic::SemanticPoolProjector<'_>|
     -> super::semantic::ProjectionResult<Vec<PortableDataComponentReflectionSpecV1>> {
        let mut out = Vec::with_capacity(comps.len());
        for comp in comps {
            out.push(PortableDataComponentReflectionSpecV1 {
                source_index: comp.source_index,
                name: comp.name.as_deref().map(str::to_owned),
                logical_type: comp.logical_type.map(|r| projector.runtime_type_recipe(r)).transpose()?,
                applications: project_reflection_apps(&comp.applications),
            });
        }
        Ok(out)
    };
    let components = project_components(&spec.components, projector)?;
    let mut variants = Vec::with_capacity(spec.variants.len());
    for variant in spec.variants.iter() {
        variants.push(PortableDataVariantReflectionSpecV1 {
            source_index: variant.source_index,
            name: variant.name.to_string(),
            applications: project_reflection_apps(&variant.applications),
            components: project_components(&variant.components, projector)?,
        });
    }
    let callable_applications = spec
        .callable_applications
        .iter()
        .map(|(cid, apps)| PortableCallableReflectionSpecV1 {
            callable: telos_semantic::metadata::stable_identity::to_stable_callable_with_context(cid, identity),
            applications: project_reflection_apps(apps),
        })
        .collect();
    Ok(PortableDeclarationReflectionSpecV1 {
        owner: to_decl(&spec.owner, identity),
        applications: project_reflection_apps(&spec.applications),
        storage_members,
        components,
        variants,
        callable_applications,
    })
}

#[cfg(test)]
mod detached_method_capture_tests {
    use super::foreign_canonical_detached_method_recipe;
    use crate::heap::{ObjRef, Object};
    use crate::method::{MethodKind, MethodObject, Signature, SignatureKind};
    use crate::vm::VM;
    use slotmap::Key;
    use std::collections::BTreeSet;
    use telos_common::selector::Selector;
    use telos_modules::identity::{ModuleId, ModulePath, SyntheticProjectIdAllocator};
    use telos_semantic::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide};
    use telos_type_meta::identity::StableProjectRef;

    fn method(vm: &mut VM) -> ObjRef {
        let selector = vm.interner.intern("read");
        vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Closure(ObjRef::null()),
        ))))
    }

    fn universe_project() -> StableProjectRef {
        StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        }
    }

    #[test]
    fn only_the_exact_foreign_canonical_method_emits_a_reference_recipe() {
        let mut vm = VM::new_native();
        let mut allocator = SyntheticProjectIdAllocator;
        let owner_module = ModuleId::synthetic(allocator.allocate(), ModulePath::root());
        let callable = CallableId::new(
            CallableOwnerId::Declaration(DeclarationId::new(owner_module, "Provider".into())),
            Selector::getter("read").expect("valid getter selector"),
            DispatchSide::Instance,
        );
        let canonical = method(&mut vm);
        vm.detached_method_objects.insert(callable.clone(), canonical);
        let local_projects = BTreeSet::from([universe_project()]);

        let recipe = foreign_canonical_detached_method_recipe(&vm, canonical, Some(&local_projects))
            .expect("canonical foreign identity is portable")
            .expect("canonical foreign method becomes a reference");
        assert_eq!(
            recipe,
            telos_compiler_artifact::executable::constant::ConstantRecipeV1::DetachedMethodRef {
                callable: telos_semantic::metadata::stable_identity::to_stable_callable(&callable),
            }
        );

        let duplicate = method(&mut vm);
        assert!(
            foreign_canonical_detached_method_recipe(&vm, duplicate, Some(&local_projects))
                .expect("metadata-equivalent duplicate remains capturable by value")
                .is_none()
        );
        assert!(
            foreign_canonical_detached_method_recipe(&vm, canonical, None)
                .expect("unbounded Universe capture owns its methods")
                .is_none()
        );
    }

    #[test]
    fn local_canonical_methods_remain_by_value() {
        let mut vm = VM::new_native();
        let callable = CallableId::new(
            CallableOwnerId::Declaration(DeclarationId::new(ModuleId::universe(ModulePath::root()), "Provider".into())),
            Selector::getter("read").expect("valid getter selector"),
            DispatchSide::Instance,
        );
        let canonical = method(&mut vm);
        vm.detached_method_objects.insert(callable, canonical);
        let local_projects = BTreeSet::from([universe_project()]);

        assert!(
            foreign_canonical_detached_method_recipe(&vm, canonical, Some(&local_projects))
                .expect("local callable identity is valid")
                .is_none()
        );
    }
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        encoded.push(char::from(HEX[usize::from(byte >> 4)]));
        encoded.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    encoded
}

fn empty_semantic_pool() -> PortableSemanticPoolV1 {
    PortableSemanticPoolV1 {
        type_recipes: Vec::new(),
        kind_recipes: Vec::new(),
        enum_specs: Vec::new(),
        variant_targets: Vec::new(),
        data_specs: Vec::new(),
        data_targets: Vec::new(),
        data_constructions: Vec::new(),
        anonymous_products: Vec::new(),
        call_environments: Vec::new(),
        associated_targets: Vec::new(),
        family_descriptors: Vec::new(),
        conditional_families: Vec::new(),
        acquired_families: Vec::new(),
        trait_family_members: Vec::new(),
        assumed_family_members: Vec::new(),
        existential_family_members: Vec::new(),
        family_operations: Vec::new(),
        family_candidate_sets: Vec::new(),
        trait_invocations: Vec::new(),
        trait_requirement_invocations: Vec::new(),
        type_parameter_class_receivers: Vec::new(),
        type_tests: Vec::new(),
        runtime_test_carriers: Vec::new(),
        exact_value_types: Vec::new(),
        existential_requirement_invocations: Vec::new(),
        existential_packs: Vec::new(),
        checked_existential_packs: Vec::new(),
        trait_call_selectors: Vec::new(),
        proxy_creation_specs: Vec::new(),
        family_restriction_specs: Vec::new(),
        type_test_surfaces: Vec::new(),
        variant_constructions: Vec::new(),
        runtime_intrinsics: Vec::new(),
        runtime_intrinsic_wrapper_certificates: Vec::new(),
        console_intrinsics: Vec::new(),
        provenance: None,
    }
}

fn object_kind(object: &Object) -> &'static str {
    match object {
        Object::Instance(_) => "instance",
        Object::Class(_) => "class",
        Object::Method(_) => "method",
        Object::Module(_) => "module",
        Object::Closure(_) => "closure",
        Object::Str(_) => "string",
        Object::Block(_) => "block",
        Object::BoundMethod(_) => "bound method",
        Object::Upvalue(_) => "upvalue",
        Object::List(_) => "mutable list",
        Object::Array(_) => "array",
        Object::Vector(_) => "vector",
        Object::Buffer(_) => "buffer",
        Object::BoundedStorage(_) => "bounded storage",
        Object::FrozenStorage(_) => "frozen storage",
        Object::Slice(_) => "slice",
        Object::ArrayLiteralBuilder(_) => "array literal builder",
        Object::Fiber(_) => "fiber",
        Object::MutMap(_) => "mutable map",
        Object::MutSet(_) => "mutable set",
        Object::Set(_) => "set",
        Object::Map(_) => "map",
        Object::SetIter(_) => "set iterator",
        Object::MapIter(_) => "map iterator",
        Object::MutableBag(_) => "mutable bag",
        Object::IndexedDict(_) => "mutable indexed dictionary",
        Object::OrderedSet(_) => "mutable ordered set",
        Object::PersistentHashNode(_) => "persistent hash node",
        Object::Bag(_) => "bag",
        Object::Bijection(_) => "bijection",
        Object::Bytes(_) => "bytes",
        Object::Tuple(_) | Object::TupleSlice(_) | Object::MetadataTuple(_) => "tuple",
        Object::Record(_) => "record",
        Object::Range(_) => "range",
        Object::Family(_) => "family",
        Object::UnboundFamily(_) => "unbound family",
        Object::SelectorPattern(_) => "selector pattern",
        Object::MethodFamily(_) => "method family",
        Object::BoundMethodFamily(_) => "bound method family",
        Object::LargeInt(_) => "large integer",
        Object::PackBuilder(_) => "pack builder",
        Object::RecordLiteralBuilder(_) => "record literal builder",
        Object::Project(_) => "project",
        Object::ExportTable(_) => "export table",
        Object::DebugFormatter(_) => "debug formatter",
        Object::DebugBuilder(_) => "debug builder",
        Object::ChildModuleTable(_) => "child module table",
        Object::ModuleIdentity(_) => "module identity",
        Object::PackageIdentity(_) => "package identity",
        Object::ProjectIdentity(_) => "project identity",
        Object::Typing(_) => "typing object",
        Object::RouteReflection(_) => "route reflection object",
        Object::Interception(_) => "interception capability",
        Object::AttributeInvocation(_) => "attribute invocation",
        Object::AttributeLayoutSlot(_) => "attribute layout slot",
        Object::StorageCell(_) => "storage cell capability",
        Object::Raised(_) => "diagnostic occurrence",
        Object::AdtCase(_) => "ADT case",
        Object::OptionSome(_) => "boxed option some",
        Object::Data(_) => "data instance",
        Object::AssociatedFamily(_) => "associated family",
        Object::Existential(_) => "existential carrier",
    }
}

fn project_immediate_constant(value: Value, mut symbol_text: impl FnMut(crate::interner::Symbol) -> String) -> Option<ConstantRecipeV1> {
    if value.is_nil() {
        Some(ConstantRecipeV1::Nil)
    } else if value.is_none() {
        Some(ConstantRecipeV1::None)
    } else if value.is_unit() {
        Some(ConstantRecipeV1::Unit)
    } else if value.is_empty_record() {
        Some(ConstantRecipeV1::EmptyRecord)
    } else if value.is_empty_pack() {
        Some(ConstantRecipeV1::EmptyPack)
    } else if let Some(value) = value.as_bool() {
        Some(ConstantRecipeV1::Boolean { value })
    } else if let Some(value) = value.as_int() {
        Some(ConstantRecipeV1::Integer { bits: value as u64 })
    } else if let Some(value) = value.as_float() {
        Some(ConstantRecipeV1::Float { bits: value.to_bits() })
    } else if let Some(value) = value.as_char() {
        Some(ConstantRecipeV1::Character { scalar: value as u32 })
    } else {
        value.symbol_value().map(|symbol| ConstantRecipeV1::Symbol { text: symbol_text(symbol) })
    }
}

/// Null output used for the isolated artifact build VM.
pub(crate) struct ArtifactBuildOutput;

impl RuntimeOutput for ArtifactBuildOutput {
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::project_immediate_constant;
    use crate::value::Value;
    use telos_compiler_artifact::executable::constant::ConstantRecipeV1;

    #[test]
    fn private_sentinels_and_singletons_are_not_projected_as_surface_constants() {
        assert!(matches!(
            project_immediate_constant(Value::nil(), |_| unreachable!("nil has no symbol")),
            Some(ConstantRecipeV1::Nil)
        ));
        assert!(project_immediate_constant(Value::uninitialized_binding(), |_| unreachable!("sentinel has no symbol")).is_none());
        assert!(
            project_immediate_constant(Value::adt_singleton(crate::adt::RuntimeVariantId(0)), |_| unreachable!(
                "singleton has no symbol"
            ))
            .is_none()
        );
        assert!(
            project_immediate_constant(Value::data_singleton(crate::data::RuntimeDataDescriptorId(0)), |_| unreachable!(
                "singleton has no symbol"
            ))
            .is_none()
        );
    }
}

#[cfg(test)]
mod case_capture_policy_tests {
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};
    use telos_type_meta::AllocationBudget;

    fn direct_case_provider() -> UniverseSourceProvider {
        let module = ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("object").expect("object module name is valid"),
        ]));
        let provider = UniverseSourceProvider::new();
        let source = provider.source_text(&module).expect("canonical Object source is available");
        let source = format!(
            "{source}\n\
trait CaptureCaseOrder {{ >(_ other: Self) -> Bool }}\n\
data CaptureCasePrice(_ amount: Int)\n\
impl CaptureCaseOrder for CaptureCasePrice {{ >(_ other: CaptureCasePrice) -> Bool = self.amount > other.amount }}\n\
data CaptureCaseComparison {{\n\
    Greater<X>(_ left: X, _ right: X) -> CaptureCaseComparison where X |= CaptureCaseOrder\n\
}}\n\
fn captureCaseGreater(_ comparison: CaptureCaseComparison) -> Bool {{\n\
    match comparison {{\n\
        CaptureCaseComparison::Greater(left, right) => left > right\n\
    }}\n\
}}\n\
export fn captureCaseProbe(_ left: Int, _ right: Int) -> Bool {{\n\
    captureCaseGreater(CaptureCaseComparison::Greater(CaptureCasePrice(left), CaptureCasePrice(right)))\n\
}}\n"
        );
        UniverseSourceProvider::with_test_source_override(module, Arc::from(source)).expect("override canonical Object source")
    }

    #[test]
    fn production_capture_preserves_validated_case_bearing_callables() {
        let provider = direct_case_provider();
        let canonical = crate::modules::canonical_universe::build_canonical_universe_program_with_provider(&provider)
            .expect("case-bearing canonical Universe product builds");

        // Ordinary production capture preserves case-trait sites and provenance
        // anchors, and the resulting image must pass full formal executable
        // validation (including fail-closed callable-local provenance proof).
        let (staged, _) =
            super::capture_canonical_universe_executable_with_attributes(&canonical).expect("production capture preserves supported case-bearing callables");
        let limits = telos_compiler_artifact::ValidationLimits::default();
        let executable_limits = telos_compiler_artifact::executable::image::ExecutableImageLimitsV1::default();
        let mut budget = AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
        let image = Arc::new(
            telos_compiler_artifact::executable::image::ExecutableImageV1::decode(staged.payload(), &limits, &executable_limits, &mut budget)
                .expect("captured case-bearing image decodes"),
        );
        assert!(
            image.prototypes.iter().any(|prototype| !prototype.case_trait_sites.is_empty()),
            "captured image retains case-trait site metadata"
        );
        let view = canonical.compiler_image_view().expect("canonical compiler view");
        crate::artifact::validate::validate_executable_image(image, view.linked.as_program(), view.formal, view.metadata, &executable_limits)
            .expect("production-captured case-bearing image passes formal admission");
    }
}
