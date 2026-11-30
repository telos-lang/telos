//! Centralized reflection object materialization, caching, and lifecycle management.

use crate::error::RuntimeError;
use crate::heap::reflection::*;
use crate::heap::{ObjRef, Object, RuntimeExportRef};
use crate::interner::Symbol;
use crate::product::finish_tuple;
use crate::typing::side_table::RuntimeCallableRef;
use crate::value::Value;
use crate::vm::VM;
use std::collections::HashMap;
use telos_modules::identity::ModuleId;
use telos_modules::package_info::{PackageArtifactIdentity, PackageAuthorDescriptor, PackageInfoDescriptor, PackageRequirementDescriptor};

fn optional_string(vm: &mut VM, value: Option<&str>) -> Result<Value, RuntimeError> {
    match value {
        Some(value) => vm.alloc_string_value(value.to_owned()).wrap_some(),
        None => Ok(Value::none()),
    }
}

fn _optional_object(value: Option<ObjRef>) -> Result<Value, RuntimeError> {
    match value {
        Some(value) => Value::obj(value).wrap_some(),
        None => Ok(Value::none()),
    }
}

/// Cache for canonical, immutable reflection descriptors.
#[derive(Debug, Default)]
pub struct ReflectionCache {
    module_identities: HashMap<String, ObjRef>,
    package_identities: HashMap<PackageArtifactIdentity, ObjRef>,
    project_identities: HashMap<String, ObjRef>,
    package_infos: HashMap<PackageArtifactIdentity, Value>,
    export_tables: HashMap<ObjRef, ObjRef>,
    child_module_tables: HashMap<ObjRef, ObjRef>,
    projects: HashMap<String, ObjRef>,
    method_descriptors: HashMap<ObjRef, Value>,
    specialized_method_descriptors: HashMap<(crate::heap::ClassId, ObjRef), Value>,
    /// Exact non-executable semantic identity retained alongside a
    /// MethodDescriptor. The descriptor's lifetime is managed by the heap;
    /// this map carries no executable authority.
    method_descriptor_callables: HashMap<ObjRef, RuntimeCallableRef>,
    attribute_stages: HashMap<telos_semantic::attribute_publication::AttributeStageKind, Value>,
    attribute_effects: HashMap<telos_semantic::attribute_publication::AttributeEffectKind, Value>,
}

impl ReflectionCache {
    fn tuple_value(vm: &mut VM, values: Vec<Value>) -> Value {
        finish_tuple(vm, values, Vec::new()).expect("reflection tuple storage construction")
    }

    fn pack_value(vm: &mut VM, values: Vec<Value>) -> Value {
        crate::product::finish_pack(vm, values, Vec::new()).expect("reflection pack storage construction")
    }

    /// Resolves a canonical source variant to its VM-local ADT identity.
    pub(crate) fn universe_variant_id(
        vm: &VM,
        owner: telos_native_meta::UniverseKey,
        variant_name: &str,
    ) -> Result<crate::adt::RuntimeVariantId, RuntimeError> {
        let selector = telos_common::selector::Selector::getter(variant_name)
            .map_err(|error| RuntimeError::Internal(format!("invalid canonical Universe variant `{variant_name}`: {error}")))?;
        let identity = telos_semantic::identity::VariantId::new(telos_semantic::core_surface::universe_declaration(owner), selector);
        vm.adt_registry
            .variant_by_semantic(&identity)
            .ok_or_else(|| RuntimeError::Internal(format!("canonical Universe variant {owner:?}::{variant_name} is not registered")))
    }

    /// Resolves a canonical source variant carrying `arity` positional payload
    /// fields. A payload variant is identified by its method selector, a
    /// nullary one by its getter.
    pub(crate) fn universe_variant_id_with_arity(
        vm: &VM,
        owner: telos_native_meta::UniverseKey,
        variant_name: &str,
        arity: usize,
    ) -> Result<crate::adt::RuntimeVariantId, RuntimeError> {
        if arity == 0 {
            return Self::universe_variant_id(vm, owner, variant_name);
        }
        let selector = telos_common::selector::Selector::method(variant_name, vec![telos_common::selector::SelectorSlot::Positional; arity])
            .map_err(|error| RuntimeError::Internal(format!("invalid canonical Universe variant `{variant_name}`: {error}")))?;
        let identity = telos_semantic::identity::VariantId::new(telos_semantic::core_surface::universe_declaration(owner), selector);
        vm.adt_registry
            .variant_by_semantic(&identity)
            .ok_or_else(|| RuntimeError::Internal(format!("canonical Universe variant {owner:?}::{variant_name} is not registered")))
    }

    /// Constructs a nullary canonical Universe ADT variant through the runtime registry.
    pub(crate) fn construct_universe_variant(vm: &mut VM, owner: telos_native_meta::UniverseKey, variant_name: &str) -> Result<Value, RuntimeError> {
        let variant = Self::universe_variant_id(vm, owner, variant_name)?;
        vm.construct_variant_value(variant, Vec::new())
    }

    fn source_universe_declaration(module_path: &[&str], name: &str) -> telos_semantic::identity::DeclarationId {
        let components = module_path
            .iter()
            .map(|component| telos_modules::ModuleComponent::from_identifier(component).expect("canonical Universe module component"))
            .collect::<Vec<_>>();
        let module = ModuleId::universe(telos_modules::ModulePath::from_components(components));
        telos_semantic::identity::DeclarationId::new(module, name.into())
    }

    fn construct_source_variant(
        vm: &mut VM,
        owner: &telos_semantic::identity::DeclarationId,
        variant_name: &str,
        values: Vec<Value>,
    ) -> Result<Value, RuntimeError> {
        let selector = if values.is_empty() {
            telos_common::selector::Selector::getter(variant_name)
        } else {
            telos_common::selector::Selector::method(variant_name, vec![telos_common::selector::SelectorSlot::Positional; values.len()])
        }
        .map_err(|error| RuntimeError::Internal(format!("invalid canonical Universe variant `{variant_name}`: {error}")))?;
        let identity = telos_semantic::identity::VariantId::new(owner.clone(), selector);
        let variant = vm
            .adt_registry
            .variant_by_semantic(&identity)
            .ok_or_else(|| RuntimeError::Internal(format!("canonical Universe variant {}::{variant_name} is not registered", owner.name)))?;
        vm.construct_variant_value(variant, values)
    }

    fn materialize_metadata_value(vm: &mut VM, literal: &telos_ast::ast::MetadataLiteral) -> Result<Value, RuntimeError> {
        use telos_ast::ast::MetadataLiteral;

        let owner = Self::source_universe_declaration(&["reflect", "metadata_value"], "MetadataValue");
        match literal {
            MetadataLiteral::Unit => Self::construct_source_variant(vm, &owner, "Unit", Vec::new()),
            MetadataLiteral::Bool(value) => Self::construct_source_variant(vm, &owner, "Bool", vec![Value::bool(*value)]),
            MetadataLiteral::Int(value) => {
                let value = vm.alloc_string_value(value.clone());
                Self::construct_source_variant(vm, &owner, "Int", vec![value])
            }
            MetadataLiteral::Float(value) => Self::construct_source_variant(vm, &owner, "Float", vec![Value::float(*value)]),
            MetadataLiteral::String(value) => {
                let value = vm.alloc_string_value(value.clone());
                Self::construct_source_variant(vm, &owner, "String", vec![value])
            }
            MetadataLiteral::Symbol(value) => {
                let value = Value::symbol(vm.interner.intern(value));
                Self::construct_source_variant(vm, &owner, "Symbol", vec![value])
            }
            MetadataLiteral::Tuple(values) => {
                let values = values
                    .iter()
                    .map(|value| Self::materialize_metadata_value(vm, value))
                    .collect::<Result<Vec<_>, _>>()?;
                let values = Self::pack_value(vm, values);
                Self::construct_source_variant(vm, &owner, "Tuple", vec![values])
            }
            MetadataLiteral::Record(fields) => {
                let field_owner = Self::source_universe_declaration(&["reflect", "metadata_value"], "MetadataField");
                let mut values = Vec::with_capacity(fields.len());
                for (name, value) in fields {
                    let name = vm.alloc_string_value(name.clone());
                    let value = Self::materialize_metadata_value(vm, value)?;
                    values.push(vm.construct_registered_data_named(&field_owner, [("name", name), ("value", value)])?);
                }
                let fields = Self::pack_value(vm, values);
                Self::construct_source_variant(vm, &owner, "Record", vec![fields])
            }
        }
    }

    /// Materializes the complete retained module metadata as source-owned data.
    pub(crate) fn construct_module_metadata(vm: &mut VM, metadata: Option<&telos_modules::metadata::ModuleMetadata>) -> Result<Value, RuntimeError> {
        let metadata_target_owner = Self::source_universe_declaration(&["reflect", "metadata_target"], "MetadataTarget");
        let attribute_owner = Self::source_universe_declaration(&["reflect", "metadata_attribute"], "MetadataAttribute");
        let mut attributes = Vec::new();
        if let Some(metadata) = metadata {
            attributes.reserve(metadata.attributes.len());
            for attribute in &metadata.attributes {
                let target_name = match attribute.target {
                    telos_modules::metadata::MetadataTarget::Module => "Module",
                    telos_modules::metadata::MetadataTarget::Package => "Package",
                    telos_modules::metadata::MetadataTarget::Project => "Project",
                };
                let target = Self::construct_source_variant(vm, &metadata_target_owner, target_name, Vec::new())?;
                let name = Value::symbol(vm.interner.intern(&attribute.name));
                let mut arguments = Vec::with_capacity(attribute.arguments.len());
                for argument in &attribute.arguments {
                    arguments.push(Self::materialize_metadata_value(vm, argument)?);
                }
                let arguments = Self::pack_value(vm, arguments);
                let value = vm.construct_registered_data_named(&attribute_owner, [("target", target), ("name", name), ("arguments", arguments)])?;
                attributes.push(value);
            }
        }
        let attributes = Self::pack_value(vm, attributes);
        let owner = Self::source_universe_declaration(&["reflect", "module_metadata"], "ModuleMetadata");
        vm.construct_registered_data_named(&owner, [("attributes", attributes)])
    }

    /// Constructs the public source-owned resolved-dependency record.
    pub(crate) fn construct_resolved_project_dependency(
        vm: &mut VM,
        alias: Symbol,
        requirement: Option<Value>,
        package_info: Value,
        root_package: ObjRef,
        origin: &std::path::Path,
    ) -> Result<Value, RuntimeError> {
        let requirement = match requirement {
            Some(value) => value.wrap_some()?,
            None => Value::none(),
        };
        // `ResolvedProjectDependency.origin` is the `Uri` of the resolved package.
        let origin = Self::construct_uri(vm, &crate::primitive::uri::file_uri(&origin.display().to_string()))?;
        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::ResolvedProjectDependency),
            [
                ("alias", Value::symbol(alias)),
                ("requirement", requirement),
                ("packageInfo", package_info),
                ("rootPackage", Value::obj(root_package)),
                ("origin", origin),
            ],
        )
    }

    /// Validates a canonical source-defined `Export` value and reads only its
    /// immutable lookup key. The key identifies live export state owned by the
    /// module; it is not itself authoritative for the exported value.
    pub(crate) fn export_lookup_key(vm: &VM, receiver: Value) -> Result<(ObjRef, Symbol, Value), RuntimeError> {
        let owner = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Export);
        let declaration = vm
            .data_registry
            .declaration(&owner)
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration is not registered".into()))?;
        let descriptor_id = declaration
            .fixed_descriptor
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration has no fixed layout".into()))?;
        let descriptor = vm
            .data_registry
            .descriptor(descriptor_id)
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration has no runtime descriptor".into()))?;
        if descriptor.semantic_owner != owner || descriptor.behavior_class != declaration.behavior_class {
            return Err(RuntimeError::Internal("canonical Export data descriptor does not match its declaration".into()));
        }

        let field_index = |name: &str| {
            declaration
                .components
                .iter()
                .find(|component| component.local_name.as_ref() == name)
                .map(|component| component.logical_index)
                .ok_or_else(|| RuntimeError::Internal(format!("canonical Export data declaration is missing `{name}`")))
        };
        if declaration.components.len() != 3 {
            return Err(RuntimeError::Internal("canonical Export data declaration has an unexpected field count".into()));
        }
        let name_index = field_index("name")?;
        let kind_index = field_index("kind")?;
        let module_index = field_index("module")?;

        let type_error = || RuntimeError::Type {
            expected: "Export",
            found: receiver.type_name(),
        };
        let data_ref = receiver.as_obj().ok_or_else(&type_error)?;
        let data = vm.heap.as_data(data_ref).ok_or_else(&type_error)?;
        if data.descriptor != descriptor_id {
            return Err(type_error());
        }

        let name_value = vm.get_data_component(receiver, name_index)?;
        let name = name_value.symbol_value().ok_or_else(|| RuntimeError::Type {
            expected: "Symbol",
            found: name_value.type_name(),
        })?;
        let kind = vm.get_data_component(receiver, kind_index)?;
        let module_value = vm.get_data_component(receiver, module_index)?;
        let module_ref = module_value
            .as_obj()
            .filter(|module_ref| matches!(vm.heap.get(*module_ref), Object::Module(_)))
            .ok_or_else(|| RuntimeError::Type {
                expected: "Module",
                found: module_value.type_name(),
            })?;

        Ok((module_ref, name, kind))
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Traces all cached object references during garbage collection.
    pub fn trace(&self, push: &mut impl FnMut(ObjRef)) {
        for obj in self.module_identities.values() {
            push(*obj);
        }
        for obj in self.package_identities.values() {
            push(*obj);
        }
        for obj in self.project_identities.values() {
            push(*obj);
        }
        for value in self.package_infos.values() {
            if let Some(obj) = value.gc_obj_ref() {
                push(obj);
            }
        }
        for obj in self.export_tables.values() {
            push(*obj);
        }
        for obj in self.child_module_tables.values() {
            push(*obj);
        }
        for obj in self.projects.values() {
            push(*obj);
        }
        for value in self.attribute_stages.values() {
            if let Some(obj) = value.gc_obj_ref() {
                push(obj);
            }
        }
        for value in self.attribute_effects.values() {
            if let Some(obj) = value.gc_obj_ref() {
                push(obj);
            }
        }
    }

    pub(crate) fn cached_method_descriptor(&self, method: ObjRef) -> Option<Value> {
        self.method_descriptors.get(&method).copied()
    }

    pub(crate) fn cache_method_descriptor(&mut self, method: ObjRef, descriptor: Value) {
        self.method_descriptors.insert(method, descriptor);
    }

    pub(crate) fn cached_method_descriptor_for_behavior(&self, behavior: Option<crate::heap::ClassId>, method: ObjRef) -> Option<Value> {
        match behavior {
            Some(class_id) => self.specialized_method_descriptors.get(&(class_id, method)).copied(),
            None => self.cached_method_descriptor(method),
        }
    }

    pub(crate) fn cache_method_descriptor_for_behavior(&mut self, behavior: Option<crate::heap::ClassId>, method: ObjRef, descriptor: Value) {
        match behavior {
            Some(class_id) => {
                self.specialized_method_descriptors.insert((class_id, method), descriptor);
            }
            None => self.cache_method_descriptor(method, descriptor),
        }
    }

    /// Descriptor caches are weak. A live table owns its selection inputs;
    /// discarded observations cannot pin retired implementations forever.
    pub(crate) fn prune_method_descriptors(&mut self, heap: &crate::heap::Heap) {
        self.method_descriptors
            .retain(|method, descriptor| heap.try_get(*method).is_some() && descriptor.as_obj().is_some_and(|id| heap.try_get(id).is_some()));
        self.specialized_method_descriptors.retain(|(class_id, method), descriptor| {
            heap.try_get(*class_id).is_some()
                && heap.try_get(*method).is_some()
                && descriptor.as_obj().is_some_and(|id| heap.try_get(id).is_some())
        });
        self.method_descriptor_callables.retain(|descriptor, _| heap.try_get(*descriptor).is_some());
    }

    pub(crate) fn method_descriptor_callable(&self, descriptor: Value) -> Option<RuntimeCallableRef> {
        descriptor.as_obj().and_then(|object| self.method_descriptor_callables.get(&object).copied())
    }

    pub(crate) fn cache_method_descriptor_callable(&mut self, descriptor: Value, callable: RuntimeCallableRef) {
        if let Some(object) = descriptor.as_obj() {
            self.method_descriptor_callables.insert(object, callable);
        }
    }

    pub(crate) fn cached_attribute_stage(&self, stage: telos_semantic::attribute_publication::AttributeStageKind) -> Option<Value> {
        self.attribute_stages.get(&stage).copied()
    }

    pub(crate) fn cache_attribute_stage(&mut self, stage: telos_semantic::attribute_publication::AttributeStageKind, value: Value) {
        self.attribute_stages.insert(stage, value);
    }

    pub(crate) fn cached_attribute_effect(&self, effect: telos_semantic::attribute_publication::AttributeEffectKind) -> Option<Value> {
        self.attribute_effects.get(&effect).copied()
    }

    pub(crate) fn cache_attribute_effect(&mut self, effect: telos_semantic::attribute_publication::AttributeEffectKind, value: Value) {
        self.attribute_effects.insert(effect, value);
    }

    /// Builds the structured `Uri` data value for already-parsed URI text.
    pub(crate) fn construct_parsed_uri(vm: &mut VM, parsed: crate::primitive::uri::ParsedUri) -> Result<Value, RuntimeError> {
        use crate::primitive::uri::ParsedUri;
        let module = &["reflect", "uri"];
        let scheme_owner = Self::source_universe_declaration(module, "UriScheme");
        let path_owner = Self::source_universe_declaration(module, "UriPath");
        let uri_owner = Self::source_universe_declaration(module, "Uri");
        let scheme_value = |vm: &mut VM, scheme: String| -> Result<Value, RuntimeError> {
            let text = vm.alloc_string_value(scheme);
            vm.construct_registered_data_named(&scheme_owner, [("text", text)])
        };
        let path_value = |vm: &mut VM, path: String| -> Result<Value, RuntimeError> {
            let text = vm.alloc_string_value(path);
            vm.construct_registered_data_named(&path_owner, [("text", text)])
        };
        match parsed {
            ParsedUri::WithAuthority {
                scheme,
                authority,
                path,
                query,
                fragment,
            } => {
                let scheme = scheme_value(vm, scheme)?;
                let user_info = optional_string(vm, authority.user_info.as_deref())?;
                let host = vm.alloc_string_value(authority.host);
                let port = match authority.port {
                    Some(port) => Value::int(i64::from(port)).wrap_some()?,
                    None => Value::none(),
                };
                let authority_owner = Self::source_universe_declaration(module, "UriAuthority");
                let authority = vm.construct_registered_data_named(&authority_owner, [("userInfo", user_info), ("host", host), ("port", port)])?;
                let path = path_value(vm, path)?;
                let query = optional_string(vm, query.as_deref())?;
                let fragment = optional_string(vm, fragment.as_deref())?;
                Self::construct_source_variant(vm, &uri_owner, "WithAuthority", vec![scheme, authority, path, query, fragment])
            }
            ParsedUri::Absolute { scheme, path, query, fragment } => {
                let scheme = scheme_value(vm, scheme)?;
                let path = path_value(vm, path)?;
                let query = optional_string(vm, query.as_deref())?;
                let fragment = optional_string(vm, fragment.as_deref())?;
                Self::construct_source_variant(vm, &uri_owner, "Absolute", vec![scheme, path, query, fragment])
            }
            ParsedUri::Opaque { scheme, part, fragment } => {
                let scheme = scheme_value(vm, scheme)?;
                let part_owner = Self::source_universe_declaration(module, "UriOpaquePart");
                let text = vm.alloc_string_value(part);
                let part = vm.construct_registered_data_named(&part_owner, [("text", text)])?;
                let fragment = optional_string(vm, fragment.as_deref())?;
                Self::construct_source_variant(vm, &uri_owner, "Opaque", vec![scheme, part, fragment])
            }
        }
    }

    /// Parses `text` and builds the structured `Uri`; invalid text is a runtime error.
    ///
    /// Used for URIs the runtime itself synthesizes, which are always valid.
    pub(crate) fn construct_uri(vm: &mut VM, text: &str) -> Result<Value, RuntimeError> {
        let parsed =
            crate::primitive::uri::parse_uri(text).map_err(|reason| RuntimeError::Internal(format!("runtime-built URI `{text}` is invalid: {reason}")))?;
        Self::construct_parsed_uri(vm, parsed)
    }

    /// Optional `Uri` for an optional descriptor string.
    fn optional_uri(vm: &mut VM, text: Option<&str>) -> Result<Value, RuntimeError> {
        match text {
            Some(text) => Self::construct_uri(vm, text)?.wrap_some(),
            None => Ok(Value::none()),
        }
    }

    /// `Result<Uri, UriSyntaxError>` for the `Uri.parse(_)` native.
    pub(crate) fn parse_uri_result(vm: &mut VM, text: &str) -> Result<Value, RuntimeError> {
        let result_owner = Self::source_universe_declaration(&["result"], "Result");
        match crate::primitive::uri::parse_uri(text) {
            Ok(parsed) => {
                let uri = Self::construct_parsed_uri(vm, parsed)?;
                Self::construct_source_variant(vm, &result_owner, "Ok", vec![uri])
            }
            Err(reason) => {
                let error_owner = Self::source_universe_declaration(&["reflect", "uri"], "UriSyntaxError");
                let reason = vm.alloc_string_value(reason);
                let error = vm.construct_registered_data_named(&error_owner, [("reason", reason)])?;
                Self::construct_source_variant(vm, &result_owner, "Err", vec![error])
            }
        }
    }

    /// Gets or creates a canonical [`ModuleIdentityObject`].
    pub fn get_or_create_module_identity(vm: &mut VM, id: &ModuleId) -> ObjRef {
        let key = format!("mod:{id}");
        if let Some(obj) = vm.reflection_cache.module_identities.get(&key) {
            return *obj;
        }
        let obj = vm.heap.alloc(Object::ModuleIdentity(Box::new(ModuleIdentityObject {
            id_str: key.clone(),
            uri_text: key.clone(),
        })));
        vm.reflection_cache.module_identities.insert(key, obj);
        obj
    }

    /// Gets or creates a canonical [`PackageIdentityObject`].
    pub fn get_or_create_package_identity(vm: &mut VM, identity: &PackageArtifactIdentity) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.package_identities.get(identity) {
            return *obj;
        }
        let obj = vm.heap.alloc(Object::PackageIdentity(Box::new(PackageIdentityObject {
            identity_str: identity.to_string(),
        })));
        vm.reflection_cache.package_identities.insert(identity.clone(), obj);
        obj
    }

    /// Gets or creates a canonical [`ProjectIdentityObject`].
    pub fn get_or_create_project_identity(vm: &mut VM, identity_str: &str) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.project_identities.get(identity_str) {
            return *obj;
        }
        let obj = vm.heap.alloc(Object::ProjectIdentity(Box::new(ProjectIdentityObject {
            identity_str: identity_str.to_string(),
        })));
        vm.reflection_cache.project_identities.insert(identity_str.to_string(), obj);
        obj
    }

    /// Constructs a source-defined `PackageAuthor` product value.
    pub fn get_or_create_package_author(vm: &mut VM, author: &PackageAuthorDescriptor) -> Result<Value, RuntimeError> {
        let name = vm.alloc_string_value(author.name.clone());
        let email = match &author.email {
            Some(email) => vm.alloc_string_value(email.clone()).wrap_some()?,
            None => Value::none(),
        };
        let url = match &author.url {
            Some(url) => Self::construct_uri(vm, url)?.wrap_some()?,
            None => Value::none(),
        };

        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::PackageAuthor),
            [("name", name), ("email", email), ("url", url)],
        )
    }

    /// Constructs a source-defined `PackageRequirement` product value.
    pub fn get_or_create_package_requirement(vm: &mut VM, req: &PackageRequirementDescriptor) -> Result<Value, RuntimeError> {
        let alias = vm.interner.intern(&req.alias);
        let package = vm.alloc_string_value(req.package.clone());
        let version_requirement = vm.alloc_string_value(req.version_requirement.clone());

        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::PackageRequirement),
            [
                ("alias", Value::symbol(alias)),
                ("package", package),
                ("versionRequirement", version_requirement),
                ("optional", Value::bool(req.optional)),
            ],
        )
    }

    /// Gets or creates a source-defined `PackageInfo` for an artifact identity.
    pub fn get_or_create_package_info(vm: &mut VM, desc: &PackageInfoDescriptor) -> Result<Value, RuntimeError> {
        if let Some(value) = vm.reflection_cache.package_infos.get(&desc.identity) {
            return Ok(*value);
        }

        let namespace = vm.interner.intern(&desc.namespace);
        let mut author_refs = Vec::with_capacity(desc.authors.len());
        for author in &desc.authors {
            author_refs.push(Self::get_or_create_package_author(vm, author)?);
        }
        let authors = Self::tuple_value(vm, author_refs);

        let homepage = Self::optional_uri(vm, desc.homepage.as_deref())?;
        let repository = Self::optional_uri(vm, desc.repository.as_deref())?;

        let mut req_refs = Vec::with_capacity(desc.requirements.len());
        for requirement in &desc.requirements {
            req_refs.push(Self::get_or_create_package_requirement(vm, requirement)?);
        }
        let requirements = Self::tuple_value(vm, req_refs);

        let identity_obj = Self::get_or_create_package_identity(vm, &desc.identity);

        let name = vm.alloc_string_value(desc.name.clone());
        let version = optional_string(vm, desc.version.as_deref())?;
        let description = optional_string(vm, desc.description.as_deref())?;
        let license = optional_string(vm, desc.license.as_deref())?;
        let default_entry = optional_string(vm, desc.default_entry.as_deref())?;
        let value = vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::PackageInfo),
            [
                ("name", name),
                ("namespace", Value::symbol(namespace)),
                ("version", version),
                ("authors", authors),
                ("description", description),
                ("license", license),
                ("homepage", homepage),
                ("repository", repository),
                ("requirements", requirements),
                ("defaultEntry", default_entry),
                ("identity", Value::obj(identity_obj)),
            ],
        )?;

        vm.reflection_cache.package_infos.insert(desc.identity.clone(), value);
        Ok(value)
    }

    /// Projects a validated manifest into source-owned data.
    pub fn construct_project_manifest(vm: &mut VM, project: &telos_modules::project::ResolvedProject) -> Result<Value, RuntimeError> {
        let manifest = project
            .manifest
            .as_ref()
            .ok_or_else(|| RuntimeError::Internal("resolved project has no manifest".into()))?;
        let namespace = Value::symbol(vm.interner.intern(manifest.namespace.as_str()));
        let mut authors = Vec::with_capacity(manifest.authors.len());
        for author in &manifest.authors {
            authors.push(Self::get_or_create_package_author(vm, &PackageAuthorDescriptor::parse(author))?);
        }
        let authors = Self::tuple_value(vm, authors);
        let mut dependencies = Vec::with_capacity(manifest.dependencies.len());
        for (alias, (_, spec)) in &manifest.dependencies {
            let alias = Value::symbol(vm.interner.intern(alias.as_str()));
            let (name, labels, payload) = match spec {
                telos_modules::manifest::DependencySpec::Registry { package, requirement } => (
                    "Registry",
                    vec!["alias", "package", "requirement"],
                    vec![
                        alias,
                        vm.alloc_string_value(package.as_str().to_owned()),
                        vm.alloc_string_value(requirement.to_string()),
                    ],
                ),
                telos_modules::manifest::DependencySpec::Path { path } => {
                    // Path dependencies are manifest-relative; a development world's
                    // root is its own source directory, not the manifest directory.
                    let base = project.manifest_dir().unwrap_or_else(|| project.root_dir.clone());
                    let path = base
                        .join(path)
                        .canonicalize()
                        .map_err(|error| RuntimeError::Internal(format!("resolved path dependency is unavailable: {error}")))?;
                    let uri = Self::construct_uri(vm, &crate::primitive::uri::file_uri(&path.display().to_string()))?;
                    ("Path", vec!["alias", "source"], vec![alias, uri])
                }
            };
            let selector = telos_common::selector::Selector::method(
                name,
                labels
                    .into_iter()
                    .map(|label| telos_common::selector::SelectorSlot::Label(label.to_owned()))
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| RuntimeError::Internal(format!("invalid project dependency variant: {error}")))?;
            let owner = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::ProjectDependencyDeclaration);
            let identity = telos_semantic::identity::VariantId::new(owner, selector);
            let variant = vm
                .adt_registry
                .variant_by_semantic(&identity)
                .ok_or_else(|| RuntimeError::Internal("project dependency variant is not registered".into()))?;
            dependencies.push(vm.construct_variant_value(variant, payload)?);
        }
        let dependencies = Self::tuple_value(vm, dependencies);
        let name = vm.alloc_string_value(manifest.name.clone());
        let version = optional_string(vm, manifest.version.as_deref())?;
        let description = optional_string(vm, manifest.description.as_deref())?;
        let license = optional_string(vm, manifest.license.as_deref())?;
        let homepage = Self::optional_uri(vm, manifest.homepage.as_deref())?;
        let repository = Self::optional_uri(vm, manifest.repository.as_deref())?;
        let source = Self::construct_uri(vm, &crate::primitive::uri::file_uri(&project.source_root.display().to_string()))?;
        let entry = optional_string(vm, manifest.entry.as_deref())?;
        let default_entry = optional_string(vm, manifest.default_entry.as_deref())?;
        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::ProjectManifest),
            [
                ("name", name),
                ("namespace", namespace),
                ("version", version),
                ("authors", authors),
                ("description", description),
                ("license", license),
                ("homepage", homepage),
                ("repository", repository),
                ("source", source),
                ("entry", entry),
                ("defaultEntry", default_entry),
                ("dependencyDeclarations", dependencies),
            ],
        )
    }

    /// Gets or creates a canonical `ExportTable` object for the given module/package.
    pub fn get_or_create_export_table(vm: &mut VM, module_ref: ObjRef) -> Result<ObjRef, RuntimeError> {
        if let Some(obj) = vm.reflection_cache.export_tables.get(&module_ref) {
            return Ok(*obj);
        }

        let mut names: Vec<Symbol> = vm.heap.module(module_ref).exports.keys().copied().collect();
        // Deterministic sort by string representation
        names.sort_by_cached_key(|s| vm.interner.lookup(*s).to_string());

        let export_kinds: Vec<(Symbol, &'static str)> = {
            let module_obj = vm.heap.module(module_ref);
            names
                .iter()
                .map(|name| {
                    let export_ref = module_obj.exports.get(name).expect("export exists");
                    let kind_name = match export_ref {
                        RuntimeExportRef::Binding(_) | RuntimeExportRef::StaticConstant(_) => "Binding",
                        RuntimeExportRef::Module(_) => "Module",
                    };
                    (*name, kind_name)
                })
                .collect()
        };

        let mut descriptors = HashMap::new();
        for (name, kind_name) in export_kinds {
            let kind = Self::construct_universe_variant(vm, telos_native_meta::UniverseKey::ExportKind, kind_name)?;
            let descriptor = vm.construct_registered_data_named(
                &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Export),
                [("name", Value::symbol(name)), ("kind", kind), ("module", Value::obj(module_ref))],
            )?;
            descriptors.insert(name, descriptor);
        }

        let names_values: Vec<Value> = names.iter().map(|s| Value::symbol(*s)).collect();
        let names_tuple = Self::tuple_value(vm, names_values);

        let table_obj = vm.heap.alloc(Object::ExportTable(Box::new(ExportTableObject {
            module: module_ref,
            names,
            names_tuple,
            descriptors,
        })));

        vm.reflection_cache.export_tables.insert(module_ref, table_obj);
        Ok(table_obj)
    }

    /// Gets or creates a canonical `ChildModuleTable` object for the given package.
    pub fn get_or_create_child_module_table(vm: &mut VM, package_ref: ObjRef) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.child_module_tables.get(&package_ref) {
            return *obj;
        }

        let pkg_id = vm.heap.module(package_ref).id.clone();
        let mut child_entries: Vec<(Symbol, ObjRef)> = Vec::new();

        // Query loaded modules in registry that are direct children of this package
        for (mod_id, record) in vm.module_registry.iter() {
            if mod_id.project == pkg_id.project {
                if let Some(parent_path) = mod_id.path.parent() {
                    if parent_path == pkg_id.path {
                        if let Some(child_comp) = mod_id.path.components().last() {
                            let sym = vm.interner.intern(child_comp.as_str());
                            child_entries.push((sym, record.object));
                        }
                    }
                }
            }
        }

        // Deterministic sort by name
        child_entries.sort_by_cached_key(|(s, _)| vm.interner.lookup(*s).to_string());

        let names: Vec<Symbol> = child_entries.iter().map(|(s, _)| *s).collect();
        let mut children = HashMap::new();
        for (s, obj) in &child_entries {
            children.insert(*s, *obj);
        }

        let names_values: Vec<Value> = names.iter().map(|s| Value::symbol(*s)).collect();
        let names_tuple = Self::tuple_value(vm, names_values);

        let table_obj = vm.heap.alloc(Object::ChildModuleTable(Box::new(ChildModuleTableObject {
            package: package_ref,
            names,
            names_tuple,
            children,
        })));

        vm.reflection_cache.child_module_tables.insert(package_ref, table_obj);
        table_obj
    }

    /// Gets or creates a canonical [`ProjectObject`].
    #[allow(clippy::too_many_arguments)]
    pub fn get_or_create_project(
        vm: &mut VM,
        name: &str,
        namespace_sym: Symbol,
        resolved_project: telos_modules::project::ResolvedProject,
        manifest: Value,
        root_package_ref: ObjRef,
        dependencies_tuple: Value,
        development_entry: Option<ObjRef>,
        identity_ref: ObjRef,
    ) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.projects.get(name) {
            return *obj;
        }

        let proj_obj = vm.heap.alloc(Object::Project(Box::new(ProjectObject {
            name: name.to_string(),
            namespace: namespace_sym,
            resolved_project,
            manifest,
            root_package: root_package_ref,
            dependencies: dependencies_tuple,
            development_entry,
            identity: identity_ref,
        })));

        vm.reflection_cache.projects.insert(name.to_string(), proj_obj);
        proj_obj
    }
}
