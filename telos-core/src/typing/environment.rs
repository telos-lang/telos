//! Runtime type recipe and compact environment registry (LANG005.C1.P3 Task 21).

use crate::typing::handle::RuntimeTypeRef;
use telos_type_meta::StableTypeParameterRef;
use telos_type_meta::identity::StableCallableRef;
use std::collections::HashMap;

/// A runtime type recipe representing either a closed type or a generic template type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeTypeRecipe {
    Closed(RuntimeTypeRef),
    Template(RuntimeTypeRef),
}

/// Executable recipe for one generic conformance evidence slot at call entry.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeConformanceSlotRecipe {
    Selection {
        callable: telos_semantic::identity::CallableId,
        selector: telos_common::selector::Selector,
        nested_slots: Box<[(u16, RuntimeConformanceSlotRecipe)]>,
    },
    Forwarded(u16),
    DerivedConditional {
        callable: telos_semantic::identity::CallableId,
        selector: telos_common::selector::Selector,
        type_bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
        nested_slots: Box<[(u16, RuntimeConformanceSlotRecipe)]>,
    },
}

/// Immutable call-entry recipe projected from the semantic call
/// specialization product. The callable identity is retained so the VM can
/// verify that a recipe is used only for its intended callee.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeCallEnvironmentRecipe {
    pub callable: StableCallableRef,
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
    pub conformance_slots: Box<[RuntimeConformanceSlotRecipe]>,
}

/// Compact identifier for an interned runtime type environment.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeTypeEnvironmentId(pub u32);

impl RuntimeTypeEnvironmentId {
    pub const EMPTY: Self = Self(0);
}

/// A compact, immutable generic substitution environment.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeTypeEnvironment {
    /// Canonical parameter -> runtime type bindings, kept sorted by parameter identity.
    pub bindings: Box<[(StableTypeParameterRef, RuntimeTypeRef)]>,
}

impl RuntimeTypeEnvironment {
    pub fn new(mut bindings: Vec<(StableTypeParameterRef, RuntimeTypeRef)>) -> Self {
        bindings.sort_by(|(a, _), (b, _)| a.cmp(b));
        Self {
            bindings: bindings.into_boxed_slice(),
        }
    }

    pub fn get(&self, param: &StableTypeParameterRef) -> Option<RuntimeTypeRef> {
        self.bindings.binary_search_by(|(p, _)| p.cmp(param)).ok().map(|idx| self.bindings[idx].1)
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }
}

/// VM-owned registry for interned runtime type environments.
#[derive(Clone, Debug)]
pub struct RuntimeTypeEnvironmentRegistry {
    environments: Vec<RuntimeTypeEnvironment>,
    interner: HashMap<RuntimeTypeEnvironment, RuntimeTypeEnvironmentId>,
}

impl Default for RuntimeTypeEnvironmentRegistry {
    fn default() -> Self {
        let empty_env = RuntimeTypeEnvironment { bindings: Box::new([]) };
        let mut interner = HashMap::new();
        interner.insert(empty_env.clone(), RuntimeTypeEnvironmentId::EMPTY);
        Self {
            environments: vec![empty_env],
            interner,
        }
    }
}

impl RuntimeTypeEnvironmentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, env: RuntimeTypeEnvironment) -> RuntimeTypeEnvironmentId {
        if let Some(&id) = self.interner.get(&env) {
            return id;
        }
        let id = RuntimeTypeEnvironmentId(self.environments.len() as u32);
        self.environments.push(env.clone());
        self.interner.insert(env, id);
        id
    }

    pub fn get(&self, id: RuntimeTypeEnvironmentId) -> Option<&RuntimeTypeEnvironment> {
        self.environments.get(id.0 as usize)
    }
}

/// Instantiates a `RuntimeTypeRecipe` against a `RuntimeTypeEnvironment`, returning a closed `RuntimeTypeRef`.
pub fn instantiate_type_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    match recipe {
        RuntimeTypeRecipe::Closed(ty) => Some(ty),
        RuntimeTypeRecipe::Template(ty) => instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::Erased, 0),
    }
}

/// Instantiates a certified membership target without erasing missing evidence.
///
/// Both recipe variants are checked. Missing parameters, unresolved projections,
/// unbound `Self`, and explicit erased type arguments make instantiation fail.
pub fn instantiate_ground_type_recipe(
    recipe: RuntimeTypeRecipe,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
) -> Option<RuntimeTypeRef> {
    let (RuntimeTypeRecipe::Closed(ty) | RuntimeTypeRecipe::Template(ty)) = recipe;
    instantiate_type_ref(ty, env, context, registry, RecipeInstantiationMode::Ground, 0)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RecipeInstantiationMode {
    Erased,
    Ground,
}

/// Outcome of reducing an associated projection against a runtime call key.
pub(crate) enum CallKeyProjection {
    /// The requirement reduced to a runtime type term.
    Reduced(RuntimeTypeRef),
    /// A `Call<S>` requirement whose value has no runtime type term yet.
    Unrepresentable,
    /// The subject is not a call key or the requirement is not owned by `Call<S>`.
    NotCallKey,
}

/// Declaration-order indices of `Call<S>`'s associated requirements.
pub(crate) const CALL_REQUIREMENT_SEL: u32 = 0;
/// `Call<S>::Generics`.
pub(crate) const CALL_REQUIREMENT_GENERICS: u32 = 1;
/// `Call<S>::Pack`.
pub(crate) const CALL_REQUIREMENT_PACK: u32 = 2;
/// `Call<S>::Arguments`, equal to `Pack`.
pub(crate) const CALL_REQUIREMENT_ARGUMENTS: u32 = 3;
/// `Call<S>::Result`.
pub(crate) const CALL_REQUIREMENT_RESULT: u32 = 4;

/// Whether a stable declaration is Universe `type.dispatch` member `name`.
pub(crate) fn is_dispatch_declaration(declaration: &telos_type_meta::StableDeclarationRef, name: &str) -> bool {
    declaration.module.project == telos_semantic::metadata::stable_identity::to_stable_project(&telos_modules::ProjectIdentity::Universe)
        && declaration.path.len() == 1
        && &*declaration.path[0] == name
        && declaration.module.path.iter().map(|component| &**component).eq(["type", "dispatch"])
}

/// Reduces `subject::requirement` when `subject` is a runtime call key and the
/// requirement belongs to `Call<S>` (or its refinement `Intercepted<S>`).
pub(crate) fn call_key_projection(
    context: &crate::typing::context::TypingContextData,
    subject: RuntimeTypeRef,
    requirement: &telos_type_meta::generic::StableAssociatedTypeRequirementRef,
) -> CallKeyProjection {
    let RuntimeTypeRef::Overlay(id) = subject else {
        return CallKeyProjection::NotCallKey;
    };
    let Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) = context.overlay.type_node(id) else {
        return CallKeyProjection::NotCallKey;
    };
    if !is_dispatch_declaration(&requirement.owner, "Call") {
        return CallKeyProjection::NotCallKey;
    }
    match (requirement.index, &key.pack) {
        (CALL_REQUIREMENT_RESULT, _) => CallKeyProjection::Reduced(key.result),
        (CALL_REQUIREMENT_PACK | CALL_REQUIREMENT_ARGUMENTS, crate::typing::overlay::RuntimeCallKeyPack::Caller(pack)) => {
            CallKeyProjection::Reduced(*pack)
        }
        // `Sel` and `Generics` are value-level requirements with no runtime
        // type term; arm-lane packs have no overlay pack node yet.
        (CALL_REQUIREMENT_SEL | CALL_REQUIREMENT_GENERICS, _) => CallKeyProjection::Unrepresentable,
        _ => CallKeyProjection::Unrepresentable,
    }
}

fn instantiate_type_ref(
    ty: RuntimeTypeRef,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<RuntimeTypeRef> {
    if depth > 64 {
        return None;
    }
    match ty {
        RuntimeTypeRef::Overlay(id) => {
            let node = context.overlay.type_node(id)?.clone();
            match node {
                crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { .. } => Some(ty),
                crate::typing::overlay::RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let new_origin = instantiate_type_ref(origin, env, context, registry, mode, depth + 1)?;
                    let mut new_args = Vec::with_capacity(arguments.len());
                    for arg in arguments.iter() {
                        new_args.push(match arg {
                            crate::typing::overlay::RuntimeStaticArgument::Term(arg) => {
                                crate::typing::overlay::RuntimeStaticArgument::Term(instantiate_type_ref(*arg, env, context, registry, mode, depth + 1)?)
                            }
                            crate::typing::overlay::RuntimeStaticArgument::RecordRow(row) => {
                                crate::typing::overlay::RuntimeStaticArgument::RecordRow(instantiate_record_row(row, env, context, registry, mode, depth + 1)?)
                            }
                            crate::typing::overlay::RuntimeStaticArgument::DynamicType if mode == RecipeInstantiationMode::Ground => return None,
                            crate::typing::overlay::RuntimeStaticArgument::DynamicType => crate::typing::overlay::RuntimeStaticArgument::DynamicType,
                            crate::typing::overlay::RuntimeStaticArgument::Value { pool, node } => {
                                if mode == RecipeInstantiationMode::Ground {
                                    require_ground_static_value(*pool, *node, context, registry, depth + 1)?;
                                }
                                crate::typing::overlay::RuntimeStaticArgument::Value { pool: *pool, node: *node }
                            }
                        });
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                        origin: new_origin,
                        arguments: new_args.into_boxed_slice(),
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Union(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(*m, env, context, registry, mode, depth + 1)?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(new_members.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements) => {
                    let mut new_elements = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        let new_ty = instantiate_type_ref(el.ty, env, context, registry, mode, depth + 1)?;
                        new_elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(new_elements.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                    let mut instantiated = Vec::with_capacity(elements.len());
                    for element in elements.iter() {
                        instantiated.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(element.ty, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(instantiated.into_boxed_slice())))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Record(fields) => {
                    let mut new_fields = Vec::with_capacity(fields.len());
                    for f in fields.iter() {
                        let new_ty = instantiate_type_ref(f.ty, env, context, registry, mode, depth + 1)?;
                        new_fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: f.key.clone(),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Record(new_fields.into_boxed_slice())),
                    )
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                    let mut new_params = Vec::with_capacity(parameters.len());
                    for p in parameters.iter() {
                        let new_ty = instantiate_type_ref(p.ty, env, context, registry, mode, depth + 1)?;
                        new_params.push(crate::typing::overlay::RuntimeCallableParameter {
                            label: p.label.clone(),
                            ty: new_ty,
                            rest: p.rest,
                        });
                    }
                    let new_return = instantiate_type_ref(return_type, env, context, registry, mode, depth + 1)?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Callable {
                        parameters: new_params.into_boxed_slice(),
                        return_type: new_return,
                    }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key) => {
                    let mut key = *key;
                    key.surface = instantiate_type_ref(key.surface, env, context, registry, mode, depth + 1)?;
                    for generic in key.generics.iter_mut() {
                        *generic = instantiate_type_ref(*generic, env, context, registry, mode, depth + 1)?;
                    }
                    key.pack = match key.pack {
                        crate::typing::overlay::RuntimeCallKeyPack::Caller(pack) => {
                            crate::typing::overlay::RuntimeCallKeyPack::Caller(instantiate_type_ref(pack, env, context, registry, mode, depth + 1)?)
                        }
                        crate::typing::overlay::RuntimeCallKeyPack::Lanes(mut lanes) => {
                            for lane in lanes.iter_mut() {
                                *lane = instantiate_type_ref(*lane, env, context, registry, mode, depth + 1)?;
                            }
                            crate::typing::overlay::RuntimeCallKeyPack::Lanes(lanes)
                        }
                    };
                    key.result = instantiate_type_ref(key.result, env, context, registry, mode, depth + 1)?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(Box::new(key))))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::Special(name) => {
                    (mode != RecipeInstantiationMode::Ground || name.as_ref() != "Dynamic").then_some(ty)
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::SelfType(Some(class)) if mode == RecipeInstantiationMode::Ground => {
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class }))
                }
                crate::typing::overlay::RuntimeOverlayTypeNode::TypeLambda { .. }
                | crate::typing::overlay::RuntimeOverlayTypeNode::SelfType(_) => {
                    (mode != RecipeInstantiationMode::Ground).then_some(ty)
                }
            }
        }
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            match &entry.form {
                telos_type_meta::type_node::TypeNode::Parameter(param) => match env.get(param) {
                    Some(bound) if mode == RecipeInstantiationMode::Ground => {
                        instantiate_type_ref(bound, env, context, registry, mode, depth + 1)
                    }
                    Some(bound) => Some(bound),
                    None if mode == RecipeInstantiationMode::Ground => None,
                    // Ordinary erased dispatch still accepts a missing binding.
                    None => Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Special("Dynamic".into()))),
                },
                telos_type_meta::type_node::TypeNode::AssociatedProjection { subject, requirement, .. } => {
                    let subject = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *subject }, env, context, registry, mode, depth + 1)?;
                    match call_key_projection(context, subject, requirement) {
                        CallKeyProjection::Reduced(reduced) => instantiate_type_ref(reduced, env, context, registry, mode, depth + 1),
                        // A requirement of `Call<S>` that has no runtime type term yet.
                        CallKeyProjection::Unrepresentable => None,
                        // Not a call-key requirement: projections stay as published.
                        CallKeyProjection::NotCallKey if mode == RecipeInstantiationMode::Ground => None,
                        CallKeyProjection::NotCallKey => Some(ty),
                    }
                }
                telos_type_meta::type_node::TypeNode::Nominal { .. }
                | telos_type_meta::type_node::TypeNode::Never
                | telos_type_meta::type_node::TypeNode::Unit
                | telos_type_meta::type_node::TypeNode::Any
                | telos_type_meta::type_node::TypeNode::ConstInt(_)
                | telos_type_meta::type_node::TypeNode::TypeForm(_) => Some(ty),
                telos_type_meta::type_node::TypeNode::Applied { origin, arguments } => {
                    if arguments
                        .iter()
                        .any(|argument| matches!(argument, telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) if row.tail.is_some() || row.remainder.is_some()))
                    {
                        // Runtime type environments bind proper type terms only.
                        // An open row cannot be made exact by erasing or closing its tail.
                        return None;
                    }
                    let new_origin = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *origin }, env, context, registry, mode, depth + 1)?;
                    let mut new_args = Vec::with_capacity(arguments.len());
                    for arg in arguments.iter() {
                        new_args.push(match arg {
                            telos_type_meta::type_node::StaticArgumentRef::Term(arg) => crate::typing::overlay::RuntimeStaticArgument::Term(
                                instantiate_type_ref(RuntimeTypeRef::Base { pool, node: *arg }, env, context, registry, mode, depth + 1)?,
                            ),
                            telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                                let mut fields = Vec::with_capacity(row.fields.len());
                                for field in row.fields.iter() {
                                    fields.push(crate::typing::overlay::RuntimeRecordField {
                                        key: telos_semantic::metadata::stable_identity::from_field_key_ref(&field.key),
                                        ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: field.ty }, env, context, registry, mode, depth + 1)?,
                                    });
                                }
                                crate::typing::overlay::RuntimeStaticArgument::RecordRow(crate::typing::overlay::RuntimeRecordRow {
                                    fields: fields.into_boxed_slice(),
                                    tail: row.tail.clone(),
                                })
                            }
                            telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => return None,
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType if mode == RecipeInstantiationMode::Ground => return None,
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType => crate::typing::overlay::RuntimeStaticArgument::DynamicType,
                            telos_type_meta::type_node::StaticArgumentRef::Value(value) => {
                                if mode == RecipeInstantiationMode::Ground {
                                    require_ground_static_value(pool, *value, context, registry, depth + 1)?;
                                }
                                crate::typing::overlay::RuntimeStaticArgument::Value { pool, node: *value }
                            }
                        });
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                        origin: new_origin,
                        arguments: new_args.into_boxed_slice(),
                    }))
                }
                telos_type_meta::type_node::TypeNode::Union(members) => {
                    let mut new_members = Vec::with_capacity(members.len());
                    for m in members.iter() {
                        new_members.push(instantiate_type_ref(
                            RuntimeTypeRef::Base { pool, node: *m },
                            env,
                            context,
                            registry,
                            mode,
                            depth + 1,
                        )?);
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Union(new_members.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::Tuple(elements) => {
                    if mode == RecipeInstantiationMode::Ground && elements.iter().any(|element| element.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    let mut new_elements = Vec::with_capacity(elements.len());
                    for el in elements.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: el.ty }, env, context, registry, mode, depth + 1)?;
                        new_elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: el.label.clone(),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(new_elements.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::Pack(pack) => {
                    if pack.positional_remainder != telos_type_meta::type_node::AnonymousTupleRemainderRef::None
                        || pack.labeled_remainder != telos_type_meta::type_node::AnonymousTupleRemainderRef::None
                        || pack.elements.iter().any(|element| element.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required)
                    {
                        return None;
                    }
                    let mut elements = Vec::with_capacity(pack.elements.len());
                    for element in pack.elements.iter() {
                        elements.push(crate::typing::overlay::RuntimeTupleElement {
                            label: element.label.clone(),
                            ty: instantiate_type_ref(RuntimeTypeRef::Base { pool, node: element.ty }, env, context, registry, mode, depth + 1)?,
                        });
                    }
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice())))
                }
                telos_type_meta::type_node::TypeNode::Record(fields) => {
                    if mode == RecipeInstantiationMode::Ground && fields.iter().any(|field| field.presence != telos_type_meta::type_node::StructuralMemberPresenceRef::Required) {
                        return None;
                    }
                    let mut new_fields = Vec::with_capacity(fields.len());
                    for f in fields.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: f.ty }, env, context, registry, mode, depth + 1)?;
                        new_fields.push(crate::typing::overlay::RuntimeRecordField {
                            key: telos_semantic::metadata::stable_identity::from_field_key_ref(&f.key),
                            ty: new_ty,
                        });
                    }
                    Some(
                        context
                            .overlay
                            .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Record(new_fields.into_boxed_slice())),
                    )
                }
                telos_type_meta::type_node::TypeNode::Callable(callable) => {
                    let mut new_params = Vec::with_capacity(callable.parameters.len());
                    for p in callable.parameters.iter() {
                        let new_ty = instantiate_type_ref(RuntimeTypeRef::Base { pool, node: p.ty }, env, context, registry, mode, depth + 1)?;
                        new_params.push(crate::typing::overlay::RuntimeCallableParameter {
                            label: p.label.clone(),
                            ty: new_ty,
                            rest: p.rest,
                        });
                    }
                    let new_return = instantiate_type_ref(
                        RuntimeTypeRef::Base {
                            pool,
                            node: callable.return_type,
                        },
                        env,
                        context,
                        registry,
                        mode,
                        depth + 1,
                    )?;
                    Some(context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Callable {
                        parameters: new_params.into_boxed_slice(),
                        return_type: new_return,
                    }))
                }
                _ if mode == RecipeInstantiationMode::Ground => None,
                _ => Some(ty),
            }
        }
    }
}

// Static arguments retain their original metadata value identity, so any type
// embedded in them must already be ground without applying frame bindings.
fn require_ground_static_value(
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::static_value::StaticValueNodeId,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    depth: usize,
) -> Option<()> {
    use telos_type_meta::static_value::StaticValueNode;

    if depth > 64 {
        return None;
    }
    let value = &registry.get_pool(pool)?.bundle.static_values.get(node.0 as usize)?.node;
    let mut children = Vec::new();
    let mut types = Vec::new();
    match value {
        StaticValueNode::Type(ty) | StaticValueNode::StaticTerm(ty) => types.push(*ty),
        StaticValueNode::Tuple(elements) => children.extend(elements.iter().copied()),
        StaticValueNode::Sequence { result_type, elements, .. } => {
            types.push(*result_type);
            children.extend(elements.iter().copied());
        }
        StaticValueNode::Record(fields) => children.extend(fields.iter().map(|(_, child)| *child)),
        StaticValueNode::Pack { positionals, labeled } => {
            children.extend(positionals.iter().copied());
            children.extend(labeled.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Data { result_type, components, .. } => {
            types.push(*result_type);
            children.extend(components.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Variant { result_type, fields, .. } => {
            types.push(*result_type);
            children.extend(fields.iter().map(|(_, child)| *child));
        }
        StaticValueNode::Unit | StaticValueNode::Bool(_) | StaticValueNode::Char(_) | StaticValueNode::Int(_)
        | StaticValueNode::FloatBits(_) | StaticValueNode::String(_) | StaticValueNode::Symbol(_) => {}
    }
    let empty = RuntimeTypeEnvironment::new(Vec::new());
    for node in types {
        instantiate_type_ref(RuntimeTypeRef::Base { pool, node }, &empty, context, registry, RecipeInstantiationMode::Ground, depth + 1)?;
    }
    for child in children {
        require_ground_static_value(pool, child, context, registry, depth + 1)?;
    }
    Some(())
}

fn instantiate_record_row(
    row: &crate::typing::overlay::RuntimeRecordRow,
    env: &RuntimeTypeEnvironment,
    context: &mut crate::typing::context::TypingContextData,
    registry: &crate::typing::registry::RuntimeTypingRegistry,
    mode: RecipeInstantiationMode,
    depth: usize,
) -> Option<crate::typing::overlay::RuntimeRecordRow> {
    if row.tail.is_some() || depth > 64 {
        return None;
    }
    let mut fields = Vec::with_capacity(row.fields.len());
    for field in row.fields.iter() {
        fields.push(crate::typing::overlay::RuntimeRecordField {
            key: field.key.clone(),
            ty: instantiate_type_ref(field.ty, env, context, registry, mode, depth + 1)?,
        });
    }
    Some(crate::typing::overlay::RuntimeRecordRow {
        fields: fields.into_boxed_slice(),
        tail: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heap::ObjRef;
    use crate::typing::context::TypingContextData;
    use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
    use crate::typing::loader::LoadedSemanticMetadata;
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeRecordRow, RuntimeStaticArgument, RuntimeTupleElement};
    use crate::typing::registry::RuntimeTypingRegistry;
    use telos_type_meta::StableTypeParameterRef;
    use telos_type_meta::bundle::SemanticMetadataBundle;
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::generic::StableTypeParameterOwnerRef;
    use telos_type_meta::header::{
        ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION,
        TYPE_METADATA_SCHEMA_VERSION,
    };
    use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};
    use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
    use telos_type_meta::type_node::{RecordFieldRef, StaticArgumentRef, StructuralMemberPresenceRef, TypeNode, TypeNodeEntry, TypeNodeId};
    use std::sync::Arc;

    fn row_test_bundle() -> (SemanticMetadataBundle, StableTypeParameterRef, StableTypeParameterRef) {
        let module = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "core".into(),
                version: "1.0.0".into(),
            },
            path: Box::new(["runtime-row-test".into()]),
        };
        let owner = StableDeclarationRef {
            module: module.clone(),
            path: Box::new(["MyRecord".into()]),
        };
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 0,
        };
        let open_tail = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 1,
        };
        let type_entry = |form| TypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let types = vec![
            type_entry(TypeNode::Nominal {
                declaration: StableDeclarationRef {
                    module: module.clone(),
                    path: Box::new(["Int".into()]),
                },
            }),
            type_entry(TypeNode::Nominal {
                declaration: StableDeclarationRef {
                    module: module.clone(),
                    path: Box::new(["String".into()]),
                },
            }),
            type_entry(TypeNode::Parameter(parameter.clone())),
            type_entry(TypeNode::Nominal { declaration: owner }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::RecordRow(telos_type_meta::type_node::RecordRowRef {
                    fields: vec![RecordFieldRef {
                        key: telos_type_meta::field_key::FieldKeyRef::Symbol("payload".into()),
                        ty: TypeNodeId(2),
                        presence: StructuralMemberPresenceRef::Required,
                    }]
                    .into_boxed_slice(),
                    tail: None,
                    remainder: None,
                })]
                .into_boxed_slice(),
            }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::RecordRow(telos_type_meta::type_node::RecordRowRef {
                    fields: vec![RecordFieldRef {
                        key: telos_type_meta::field_key::FieldKeyRef::Symbol("payload".into()),
                        ty: TypeNodeId(2),
                        presence: StructuralMemberPresenceRef::Required,
                    }]
                    .into_boxed_slice(),
                    tail: Some(open_tail.clone()),
                    remainder: None,
                })]
                .into_boxed_slice(),
            }),
            type_entry(TypeNode::Applied {
                origin: TypeNodeId(3),
                arguments: vec![StaticArgumentRef::Term(TypeNodeId(0))].into_boxed_slice(),
            }),
        ];
        let bundle = SemanticMetadataBundle {
            header: telos_type_meta::header::SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
                producer: ProducerIdentity("typing-test".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: vec![KindNodeEntry {
                node: KindNode::Type,
                structural_fingerprint: Fingerprint128::ZERO,
            }]
            .into_boxed_slice(),
            types: types.into_boxed_slice(),
            scoped_types: Box::new([]),
            parameters: Box::new([]),
            generic_signatures: Box::new([]),
            declarations: Box::new([]),
            static_domains: Box::new([]),
            aliases: Box::new([]),
            callables: Box::new([]),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            extensions: Box::new([]),
        };
        (bundle, parameter, open_tail)
    }

    fn row_test_registry(bundle: SemanticMetadataBundle) -> RuntimeTypingRegistry {
        let mut registry = RuntimeTypingRegistry::new();
        registry.register_pool(LoadedSemanticMetadata::new(MetadataPoolId(0), Arc::new(bundle)));
        registry
    }

    #[test]
    fn test_type_environment_interning_and_lookup() {
        let mut registry = RuntimeTypeEnvironmentRegistry::new();
        assert_eq!(RuntimeTypeEnvironmentId::EMPTY.0, 0);
        assert!(registry.get(RuntimeTypeEnvironmentId::EMPTY).unwrap().is_empty());

        let param = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(StableDeclarationRef {
                module: telos_type_meta::identity::StableModuleRef {
                    project: telos_type_meta::identity::StableProjectRef::Builtin {
                        namespace: "core".into(),
                        version: "1.0.0".into(),
                    },
                    path: Box::new(["test".into()]),
                },
                path: Box::new(["Foo".into()]),
            }),
            index: 0,
        };
        let int_ty = RuntimeTypeRef::Overlay(crate::typing::handle::RuntimeOverlayTypeId(1));
        let env = RuntimeTypeEnvironment::new(vec![(param.clone(), int_ty)]);

        let id = registry.intern(env.clone());
        assert_eq!(registry.intern(env), id);
        assert_eq!(registry.get(id).unwrap().get(&param), Some(int_ty));
    }

    #[test]
    fn test_instantiate_type_recipe_closed_and_template() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();

        let dummy_class = ObjRef::from_opaque_u64(1);
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: dummy_class });
        let closed_recipe = RuntimeTypeRecipe::Closed(int_ty);
        let empty_env = RuntimeTypeEnvironment::new(vec![]);

        assert_eq!(instantiate_type_recipe(closed_recipe, &empty_env, &mut context, &registry), Some(int_ty));

        // Template with overlay tuple containing int_ty
        let tuple_ty = context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement { label: None, ty: int_ty }])));
        let template_recipe = RuntimeTypeRecipe::Template(tuple_ty);

        assert_eq!(instantiate_type_recipe(template_recipe, &empty_env, &mut context, &registry), Some(tuple_ty));
    }

    #[test]
    fn ground_recipe_rejects_missing_and_transitively_missing_parameters() {
        let (bundle, parameter, _) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let empty = RuntimeTypeEnvironment::new(Vec::new());
        let template = RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(2) };
        let int_type = RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(0) };
        for recipe in [RuntimeTypeRecipe::Closed(template), RuntimeTypeRecipe::Template(template)] {
            assert_eq!(instantiate_ground_type_recipe(recipe, &empty, &mut context, &registry), None);
        }
        let nested = context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([RuntimeTupleElement {
            label: None,
            ty: template,
        }])));
        assert_eq!(instantiate_ground_type_recipe(RuntimeTypeRecipe::Closed(nested), &empty, &mut context, &registry), None);
        let recursive = RuntimeTypeEnvironment::new(vec![(parameter.clone(), template)]);
        assert_eq!(instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(template), &recursive, &mut context, &registry), None);
        let bound = RuntimeTypeEnvironment::new(vec![(parameter, int_type)]);
        assert_eq!(instantiate_ground_type_recipe(RuntimeTypeRecipe::Template(template), &bound, &mut context, &registry), Some(int_type));

        let erased = instantiate_type_recipe(RuntimeTypeRecipe::Template(template), &empty, &mut context, &registry).expect("ordinary erased recipe");
        assert!(matches!(
            erased,
            RuntimeTypeRef::Overlay(id) if matches!(context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::Special(name)) if name.as_ref() == "Dynamic")
        ));
    }

    #[test]
    fn ground_recipe_rejects_erased_arguments_and_unbound_self() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let empty = RuntimeTypeEnvironment::new(Vec::new());
        let dynamic = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Dynamic".into()));
        let self_type = context.overlay.type_ref(RuntimeOverlayTypeNode::SelfType(None));
        let nominal = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: ObjRef::from_opaque_u64(1) });
        let erased_application = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: nominal,
            arguments: Box::new([RuntimeStaticArgument::DynamicType]),
        });
        for ty in [dynamic, self_type, erased_application] {
            assert_eq!(instantiate_ground_type_recipe(RuntimeTypeRecipe::Closed(ty), &empty, &mut context, &registry), None);
        }
    }

    #[test]
    fn ground_call_key_projection_reduces_exact_arm_pack_and_result() {
        let (mut bundle, parameter, _) = row_test_bundle();
        let mut types = bundle.types.into_vec();
        for requirement in [CALL_REQUIREMENT_ARGUMENTS, CALL_REQUIREMENT_RESULT] {
            types.push(TypeNodeEntry {
                kind: KindNodeId(0),
                form: TypeNode::AssociatedProjection {
                    subject: TypeNodeId(2),
                    trait_application: telos_type_meta::generic::StableTraitApplicationRef {
                        declaration: call_requirement("Call", &["type", "dispatch"], requirement).owner,
                        arguments: Box::new([]),
                    },
                    requirement: call_requirement("Call", &["type", "dispatch"], requirement),
                },
                structural_fingerprint: Fingerprint128::ZERO,
            });
        }
        bundle.types = types.into_boxed_slice();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_type = RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(0) };
        let string_type = RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(1) };
        let pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Pack(Box::new([
            RuntimeTupleElement { label: None, ty: int_type },
            RuntimeTupleElement { label: Some("debug".into()), ty: string_type },
        ])));
        let (arm, result) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(pack));
        let env = RuntimeTypeEnvironment::new(vec![(parameter, arm)]);
        let arguments_projection = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(7) });
        let result_projection = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(8) });
        assert_eq!(instantiate_ground_type_recipe(arguments_projection, &env, &mut context, &registry), Some(pack));
        assert_eq!(instantiate_ground_type_recipe(result_projection, &env, &mut context, &registry), Some(result));

        let nonground = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(instantiate_ground_type_recipe(arguments_projection, &nonground, &mut context, &registry), None);
        let nonkey = RuntimeTypeEnvironment::new(vec![(env.bindings[0].0.clone(), int_type)]);
        assert_eq!(instantiate_ground_type_recipe(result_projection, &nonkey, &mut context, &registry), None);
    }

    #[test]
    fn applied_record_row_arguments_preserve_identity_and_substitute_closed_fields() {
        let (bundle, parameter, _) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(101),
        });
        let string_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(102),
        });
        let int_env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), int_ty)]);
        let string_env = RuntimeTypeEnvironment::new(vec![(parameter.clone(), string_ty)]);
        let int_recipe = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(4),
        });
        let base_application = RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(4),
        };
        assert!(matches!(
            crate::typing::inspect::static_arguments(&context, &registry, base_application)
                .expect("metadata row argument is inspectable")
                .as_slice(),
            [RuntimeStaticArgument::RecordRow(row)]
                if row.fields[0].ty == (RuntimeTypeRef::Base { pool: MetadataPoolId(0), node: TypeNodeId(2) })
        ));
        assert_eq!(
            crate::typing::inspect::arguments(&context, &registry, base_application),
            None,
            "metadata row arguments are not projected as proper type arguments"
        );

        let int_application = instantiate_type_recipe(int_recipe, &int_env, &mut context, &registry).expect("closed row specializes");
        let int_application_again = instantiate_type_recipe(int_recipe, &int_env, &mut context, &registry).expect("repeat specializes");
        let string_application = instantiate_type_recipe(int_recipe, &string_env, &mut context, &registry).expect("string row specializes");
        assert_eq!(
            int_application, int_application_again,
            "the overlay interner reuses an identical exact row type"
        );
        assert_ne!(
            int_application, string_application,
            "different closed row field types retain distinct exact identities"
        );

        let RuntimeTypeRef::Overlay(int_id) = int_application else {
            panic!("instantiated applied type is overlaid")
        };
        let RuntimeTypeRef::Overlay(string_id) = string_application else {
            panic!("instantiated applied type is overlaid")
        };
        let RuntimeOverlayTypeNode::Applied { arguments: int_arguments, .. } = context.overlay.type_node(int_id).expect("interned int application") else {
            panic!("applied runtime type")
        };
        let RuntimeOverlayTypeNode::Applied {
            arguments: string_arguments, ..
        } = context.overlay.type_node(string_id).expect("interned string application")
        else {
            panic!("applied runtime type")
        };
        let RuntimeStaticArgument::RecordRow(int_row) = &int_arguments[0] else {
            panic!("row remains a distinct static argument")
        };
        let RuntimeStaticArgument::RecordRow(string_row) = &string_arguments[0] else {
            panic!("row remains a distinct static argument")
        };
        assert_eq!(
            int_row.fields.as_ref(),
            &[RuntimeRecordField {
                key: telos_semantic::field_key::FieldKey::symbol("payload"),
                ty: int_ty
            }]
        );
        assert_eq!(
            string_row.fields.as_ref(),
            &[RuntimeRecordField {
                key: telos_semantic::field_key::FieldKey::symbol("payload"),
                ty: string_ty
            }]
        );
        assert_eq!(int_row.tail, None);
        assert_eq!(string_row.tail, None);
        assert_eq!(
            crate::typing::inspect::arguments(&context, &registry, int_application),
            None,
            "the legacy proper-type argument projection cannot flatten a row argument"
        );
        assert_eq!(
            crate::typing::inspect::static_arguments(&context, &registry, int_application)
                .expect("heterogeneous arguments remain inspectable")
                .len(),
            1
        );

        let overlay_template = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: int_ty,
            arguments: vec![RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: Box::new([RuntimeRecordField {
                    key: telos_semantic::field_key::FieldKey::symbol("payload"),
                    ty: RuntimeTypeRef::Base {
                        pool: MetadataPoolId(0),
                        node: TypeNodeId(2),
                    },
                }]),
                tail: None,
            })]
            .into_boxed_slice(),
        });
        let overlay_instantiated = instantiate_type_recipe(RuntimeTypeRecipe::Template(overlay_template), &int_env, &mut context, &registry)
            .expect("overlay row types use the same substitution path");
        let RuntimeTypeRef::Overlay(overlay_id) = overlay_instantiated else {
            panic!("instantiated overlay application")
        };
        let RuntimeOverlayTypeNode::Applied { arguments, .. } = context.overlay.type_node(overlay_id).expect("overlay application") else {
            panic!("applied overlay")
        };
        let RuntimeStaticArgument::RecordRow(overlay_row) = &arguments[0] else {
            panic!("overlay row remains a row")
        };
        assert_eq!(
            overlay_row.fields[0].ty, int_ty,
            "overlay row parameter is substituted from the runtime environment"
        );

        let proper_record = context.overlay.type_ref(RuntimeOverlayTypeNode::Record(Box::new([RuntimeRecordField {
            key: telos_semantic::field_key::FieldKey::symbol("payload"),
            ty: int_ty,
        }])));
        let row_applied = context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin: int_ty,
            arguments: vec![RuntimeStaticArgument::RecordRow(RuntimeRecordRow {
                fields: Box::new([RuntimeRecordField {
                    key: telos_semantic::field_key::FieldKey::symbol("payload"),
                    ty: int_ty,
                }]),
                tail: None,
            })]
            .into_boxed_slice(),
        });
        assert_ne!(proper_record, row_applied, "a row argument is not a proper structural Record type");

        let ordinary_type_application = instantiate_type_recipe(
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(6),
            }),
            &int_env,
            &mut context,
            &registry,
        )
        .expect("ordinary type-only Applied remains supported");
        let RuntimeTypeRef::Overlay(ordinary_id) = ordinary_type_application else {
            panic!("ordinary applied type is overlaid")
        };
        let RuntimeOverlayTypeNode::Applied { arguments, .. } = context.overlay.type_node(ordinary_id).expect("ordinary applied node") else {
            panic!("ordinary applied type")
        };
        assert!(matches!(arguments.as_ref(), [RuntimeStaticArgument::Term(_)]));
    }

    #[test]
    fn open_record_row_tail_is_not_erased_during_exact_instantiation() {
        let (bundle, parameter, open_tail) = row_test_bundle();
        let registry = row_test_registry(bundle);
        let mut context = TypingContextData::new(Box::new([]));
        let int_ty = context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: ObjRef::from_opaque_u64(103),
        });
        let env = RuntimeTypeEnvironment::new(vec![(parameter, int_ty)]);
        let open_recipe = RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
            pool: MetadataPoolId(0),
            node: TypeNodeId(5),
        });

        assert!(open_tail.index > 0);
        assert_eq!(instantiate_type_recipe(open_recipe, &env, &mut context, &registry), None);
    }

    fn call_requirement(owner: &str, module: &[&str], index: u32) -> telos_type_meta::generic::StableAssociatedTypeRequirementRef {
        telos_type_meta::generic::StableAssociatedTypeRequirementRef {
            owner: StableDeclarationRef {
                module: StableModuleRef {
                    project: telos_semantic::metadata::stable_identity::to_stable_project(&telos_modules::ProjectIdentity::Universe),
                    path: module.iter().map(|component| Box::<str>::from(*component)).collect(),
                },
                path: Box::new([owner.into()]),
            },
            index,
        }
    }

    fn call_key(context: &mut TypingContextData, pack: crate::typing::overlay::RuntimeCallKeyPack) -> (RuntimeTypeRef, RuntimeTypeRef) {
        let surface = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Surface".into()));
        let result = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Result".into()));
        let selector = crate::interner::Interner::with_capacity(1).intern("render(_)");
        let key = context.overlay.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(crate::typing::overlay::RuntimeCallKey {
            surface,
            selector,
            generics: Box::new([]),
            pack,
            result,
            intercepted: true,
        })));
        (key, result)
    }

    /// `Arm::Result` reduces through a ground key; the caller pack reduces
    /// for `Pack`/`Arguments`, and arm lanes stay unrepresentable.
    #[test]
    fn call_key_projection_reduces_call_requirements() {
        let mut context = TypingContextData::new(Box::new([]));
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, result) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        let dispatch = ["type", "dispatch"];
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::Reduced(reduced) if reduced == result
        ));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_ARGUMENTS)),
            CallKeyProjection::Reduced(reduced) if reduced == caller_pack
        ));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_SEL)),
            CallKeyProjection::Unrepresentable
        ));
        let (arm, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Lanes(Box::new([caller_pack])));
        assert!(matches!(
            call_key_projection(&context, arm, &call_requirement("Call", &dispatch, CALL_REQUIREMENT_PACK)),
            CallKeyProjection::Unrepresentable
        ));
    }

    /// Requirements of other traits, or non-key subjects, are left alone.
    #[test]
    fn call_key_projection_ignores_foreign_requirements_and_subjects() {
        let mut context = TypingContextData::new(Box::new([]));
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        assert!(matches!(
            call_key_projection(&context, site, &call_requirement("Call", &["user", "dispatch"], CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::NotCallKey
        ));
        assert!(matches!(
            call_key_projection(&context, caller_pack, &call_requirement("Call", &["type", "dispatch"], CALL_REQUIREMENT_RESULT)),
            CallKeyProjection::NotCallKey
        ));
    }

    /// Instantiation rebuilds a key component-wise and re-interns it.
    #[test]
    fn call_key_instantiation_is_identity_for_ground_keys() {
        let mut context = TypingContextData::new(Box::new([]));
        let registry = RuntimeTypingRegistry::new();
        let caller_pack = context.overlay.type_ref(RuntimeOverlayTypeNode::Special("CallerPack".into()));
        let (site, _) = call_key(&mut context, crate::typing::overlay::RuntimeCallKeyPack::Caller(caller_pack));
        let env = RuntimeTypeEnvironment::new(Vec::new());
        assert_eq!(instantiate_type_recipe(RuntimeTypeRecipe::Template(site), &env, &mut context, &registry), Some(site));
    }
}
