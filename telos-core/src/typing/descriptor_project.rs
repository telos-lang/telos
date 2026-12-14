//! Projects source-owned `TypeDescriptor` values back into runtime type handles.
//!
//! This is the exact inverse of
//! [`crate::typing::descriptor_materialize::reify_runtime_type`]: a closed
//! Universe `TypeDescriptor` value (built by Telos code or by the reifier)
//! becomes a [`RuntimeTypeRef`] that is
//! [`crate::typing::identity::equivalent`] to the type it describes.
//!
//! Rules:
//!
//! * nominal heads resolve through stable declaration identity: the
//!   `TypeConstructor`'s owning module object yields its runtime
//!   [`telos_modules::ModuleId`], and the registry's declaration-identity index
//!   maps `(module, declaration name)` to the [`StableDeclarationRef`]; type
//!   display strings are never consulted;
//! * composite forms are interned as runtime overlay nodes;
//! * forms whose runtime representation lives only in metadata (`Top`,
//!   `Bottom`, `Unit`, integer `Singleton`) reuse an existing metadata node of
//!   exactly that form from a loaded pool, since the overlay has no such node;
//! * every descriptor form without an exact runtime form is
//!   [`DescriptorProjectError::Unsupported`], and ill-formed values are
//!   [`DescriptorProjectError::Malformed`]; nothing is approximated.
//!
//! The projection allocates no heap objects; it only reads the descriptor graph
//! and interns overlay nodes.

use crate::heap::{ClassId, Object};
use crate::primitive::route_reflection::universe_declaration;
use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
use crate::typing::overlay::{
    RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeStaticArgument, RuntimeSurfaceEntry, RuntimeSurfaceRestEntry,
    RuntimeSurfaceRouteArm, RuntimeSurfaceRow, RuntimeTupleElement,
};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{RestParameterShape, Selector, SelectorBase, SelectorDomain, SelectorKind, SelectorSlot, SurfaceRestDomain};
use telos_semantic::field_key::FieldKey;
use telos_semantic::identity::DeclarationId;
use telos_type_meta::identity::StableDeclarationRef;
use telos_type_meta::scalar::StaticInt;
use telos_type_meta::type_node::{TypeNode, TypeNodeId};

/// Why a descriptor could not be projected exactly.
#[derive(Debug, Clone)]
pub(crate) enum DescriptorProjectError {
    /// The descriptor form is well-formed but has no exact runtime type form yet.
    Unsupported(String),
    /// The value is not a well-formed TypeDescriptor (wrong class, missing component, unknown constructor).
    Malformed(String),
}

impl std::fmt::Display for DescriptorProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported(message) => write!(f, "unsupported type descriptor: {message}"),
            Self::Malformed(message) => write!(f, "malformed type descriptor: {message}"),
        }
    }
}

/// Result of one projection step.
type Projected<T> = Result<T, DescriptorProjectError>;

/// Maximum descriptor nesting followed, mirroring the reifier's limit.
const MAX_PROJECT_DEPTH: usize = 128;

///Projects one closed `TypeDescriptor` value to its exact runtime type handle.
pub(crate) fn project_type_descriptor(vm: &mut VM, descriptor: Value) -> Result<RuntimeTypeRef, DescriptorProjectError> {
    project(vm, descriptor, 0)
}

/// Resolves a `TypeConstructor` value to its stable declaration identity.
pub(crate) fn project_type_constructor_declaration(vm: &VM, head: Value) -> Result<StableDeclarationRef, DescriptorProjectError> {
    Ok(constructor(vm, head)?.declaration)
}

fn unsupported<T>(message: impl Into<String>) -> Projected<T> {
    Err(DescriptorProjectError::Unsupported(message.into()))
}

fn malformed<T>(message: impl Into<String>) -> Projected<T> {
    Err(DescriptorProjectError::Malformed(message.into()))
}

/// Declaration identity of one `reflect.type_descriptor` data or sum.
fn descriptor_owner(name: &str) -> DeclarationId {
    universe_declaration(&["reflect", "type_descriptor"], name)
}

/// Returns the case name of `value` when it is a variant of the sum `owner`.
fn case_of(vm: &VM, value: Value, owner: &DeclarationId) -> Option<String> {
    let variant = vm.runtime_variant_of(value)?;
    let descriptor = vm.adt_registry.variant_descriptor(variant)?;
    if &descriptor.semantic_id.owner != owner {
        return None;
    }
    descriptor.semantic_id.selector.name().map(str::to_owned)
}

/// Reads the case name of `value` as a variant of `owner`, or reports it malformed.
fn expect_case(vm: &VM, value: Value, owner: &str) -> Projected<String> {
    case_of(vm, value, &descriptor_owner(owner)).map_or_else(|| malformed(format!("expected a {owner} value")), Ok)
}

/// Reads payload slot `index` of a case value.
fn payload(vm: &VM, value: Value, index: usize, context: &str) -> Projected<Value> {
    vm.case_payload_at(value, index)
        .map_err(|error| DescriptorProjectError::Malformed(format!("{context} payload {index} is missing: {error}")))
}

/// Reads one named component of a source-owned data product of `owner`.
fn component(vm: &VM, value: Value, owner: &DeclarationId, name: &str) -> Projected<Value> {
    let missing = || DescriptorProjectError::Malformed(format!("expected a {} value with component `{name}`", owner.name));
    let declaration = vm.data_registry.declaration(owner).ok_or_else(missing)?;
    let data = value.as_obj().and_then(|id| vm.heap.as_data(id)).ok_or_else(missing)?;
    let descriptor = vm.data_registry.descriptor(data.descriptor).ok_or_else(missing)?;
    if descriptor.semantic_owner != declaration.owner {
        return Err(missing());
    }
    let ordinal = declaration
        .components
        .iter()
        .find(|candidate| candidate.local_name.as_ref() == name)
        .ok_or_else(missing)?
        .id
        .index;
    vm.get_data_component(value, ordinal).map_err(|_| missing())
}

/// Reads the positional elements of a `PositionalPack`.
fn positionals_imm(vm: &VM, value: Value, context: &str) -> Projected<Vec<Value>> {
    let view = vm
        .product_seq_view(value)
        .ok_or_else(|| DescriptorProjectError::Malformed(format!("{context} is not a PositionalPack")))?;
    if view.labeled_len() != 0 {
        return malformed(format!("{context} must not contain labeled values"));
    }
    Ok(view.positionals())
}

fn positionals(vm: &mut VM, value: Value, context: &str) -> Projected<Vec<Value>> {
    if let Some(id) = value.as_obj().filter(|id| vm.heap.as_metadata_tuple(*id).is_some()) {
        return crate::typing::descriptor_materialize::materialize_metadata_tuple_all(vm, id)
            .map_err(|err| DescriptorProjectError::Malformed(format!("{context} materialization failed: {err}")));
    }
    positionals_imm(vm, value, context)
}

/// Reads an interned symbol's text.
fn symbol_text(vm: &VM, value: Value, context: &str) -> Projected<Box<str>> {
    let symbol = value
        .symbol_value()
        .ok_or_else(|| DescriptorProjectError::Malformed(format!("{context} is not a Symbol")))?;
    Ok(vm.resolve_symbol(symbol).into())
}

fn project(vm: &mut VM, descriptor: Value, depth: usize) -> Projected<RuntimeTypeRef> {
    if depth > MAX_PROJECT_DEPTH {
        return unsupported("type descriptor nesting exceeds the reflection limit");
    }
    let next = depth + 1;
    let case = expect_case(vm, descriptor, "TypeDescriptor")?;
    match case.as_str() {
        "Top" => metadata_node(vm, "Top", |form| matches!(form, TypeNode::Any)),
        "Bottom" => metadata_node(vm, "Bottom", |form| matches!(form, TypeNode::Never)),
        "Applied" | "Existential" => {
            let head = payload(vm, descriptor, 0, &case)?;
            let arguments = payload(vm, descriptor, 1, &case)?;
            let constructor = constructor(vm, head)?;
            if constructor.is_trait != (case == "Existential") {
                return malformed(if constructor.is_trait {
                    "TypeDescriptor.Applied names a trait constructor; traits used as types are Existential"
                } else {
                    "TypeDescriptor.Existential names a non-trait constructor"
                });
            }
            let arguments = positionals(vm, arguments, "type arguments")?;
            applied(vm, &constructor, &arguments, next)
        }
        "Tuple" => {
            use crate::typing::overlay::RuntimePackRemainder;
            let (shape_name, elem_name, tail_name) = ("TupleShapeDescriptor", "TupleElementDescriptor", "TupleTailDescriptor");
            let shape = payload(vm, descriptor, 0, &case)?;
            let owner = descriptor_owner(shape_name);
            let entries = positionals(vm, component(vm, shape, &owner, "elements")?, "tuple elements")?;
            let mut elements = Vec::with_capacity(entries.len());
            let mut labels = std::collections::HashSet::new();
            for entry in entries {
                let (label, ty) = match expect_case(vm, entry, elem_name)?.as_str() {
                    "Positional" => {
                        if !labels.is_empty() {
                            return malformed("positional entry after labeled entry");
                        }
                        (None, payload(vm, entry, 0, "Positional")?)
                    }
                    "Labeled" => {
                        let label = symbol_text(vm, payload(vm, entry, 0, "Labeled")?, "tuple label")?;
                        if !labels.insert(label.clone()) {
                            return malformed("duplicate label");
                        }
                        (Some(label), payload(vm, entry, 1, "Labeled")?)
                    }
                    _ => return malformed(format!("unknown {elem_name} case")),
                };
                elements.push(RuntimeTupleElement {
                    label,
                    ty: project(vm, ty, next)?,
                });
            }
            let mut tail = |name| -> Projected<RuntimePackRemainder> {
                let value = component(vm, shape, &owner, name)?;
                Ok(match expect_case(vm, value, tail_name)?.as_str() {
                    "Closed" => RuntimePackRemainder::None,
                    "Unconstrained" => RuntimePackRemainder::Unconstrained,
                    "Typed" => RuntimePackRemainder::Typed(project(vm, payload(vm, value, 0, "Typed")?, next)?),
                    _ => return malformed(format!("unknown {tail_name} case")),
                })
            };
            let positional_remainder = tail("positionalTail")?;
            let labeled_remainder = tail("labeledTail")?;
            if elements.is_empty() && positional_remainder == RuntimePackRemainder::None && labeled_remainder == RuntimePackRemainder::None {
                if let Some(unit) = find_metadata_node(vm, |form| matches!(form, TypeNode::Unit)) {
                    return Ok(unit);
                }
            }
            match vm
                .runtime_typing_context
                .try_tuple_ref(&vm.typing_registry, elements.into(), positional_remainder, labeled_remainder)
            {
                Some(ty) => Ok(ty),
                None => malformed("invalid Tuple descriptor payload"),
            }
        }
        "Union" => {
            let members = positionals(vm, payload(vm, descriptor, 0, "Union")?, "union members")?;
            let projected = members.into_iter().map(|member| project(vm, member, next)).collect::<Projected<Vec<_>>>()?;
            Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Union(projected.into())))
        }
        "Intersection" => {
            let members = positionals(vm, payload(vm, descriptor, 0, "Intersection")?, "intersection members")?;
            let projected = members.into_iter().map(|member| project(vm, member, next)).collect::<Projected<Vec<_>>>()?;
            Ok(vm
                .runtime_typing_context
                .overlay
                .type_ref(RuntimeOverlayTypeNode::Intersection(projected.into())))
        }
        "Record" => record(vm, payload(vm, descriptor, 0, "Record")?, next),
        "Callable" => callable(vm, payload(vm, descriptor, 0, "Callable")?, next),
        "Singleton" => {
            let value = payload(vm, descriptor, 0, "Singleton")?;
            let Some(small) = value.as_int() else {
                return unsupported("only integer singleton types have an exact runtime type form");
            };
            let expected = StaticInt::Small(small);
            metadata_node(
                vm,
                "integer Singleton",
                |form| matches!(form, TypeNode::ConstInt(value) if value.clone().normalized() == expected),
            )
        }
        "Meta" => {
            let instance = project(vm, payload(vm, descriptor, 0, "Meta")?, next)?;
            let declaration = meta_declaration(vm)?;
            let origin = nominal(vm, &declaration)?;
            Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin,
                arguments: Box::new([RuntimeStaticArgument::Term(instance)]),
            }))
        }
        "Parameter" => {
            let identity = payload(vm, descriptor, 0, "Parameter")?;
            match expect_case(vm, identity, "ParameterIdentity")?.as_str() {
                "Declaration" => unsupported("declaration-owned type parameters are free and have no closed runtime type form"),
                "Binder" => unsupported("binder type parameters are free and have no closed runtime type form"),
                other => malformed(format!("unknown ParameterIdentity case `{other}`")),
            }
        }
        "Variant" => unsupported("variant types have no exact runtime type form"),
        "Routes" => unsupported("route-set types have no exact runtime type form"),
        "Surface" => surface(vm, payload(vm, descriptor, 0, "Surface")?, next),
        "Generated" => unsupported("generated types have no exact runtime type form"),
        other => malformed(format!("unknown TypeDescriptor case `{other}`")),
    }
}

/// Identity facts read from one `TypeConstructor` value.
struct Constructor {
    /// Stable declaration that owns the nominal head.
    declaration: StableDeclarationRef,
    /// Number of declared type parameters.
    arity: usize,
    /// Whether the declaration form is `Trait`.
    is_trait: bool,
}

/// Resolves a `TypeConstructor` value to its stable declaration identity.
///
/// The constructor's owning module object carries its runtime module identity;
/// the registry maps `(module, declaration name)` to the stable declaration that
/// was registered for it. A constructor whose declaration is not registered in
/// this VM is reported, not guessed.
fn constructor(vm: &VM, head: Value) -> Projected<Constructor> {
    let owner = descriptor_owner("TypeConstructor");
    let name = symbol_text(vm, component(vm, head, &owner, "name")?, "TypeConstructor.name")?;
    let module = component(vm, head, &owner, "module")?;
    let module_id = match module.as_obj().and_then(|object| vm.heap.try_get(object)) {
        Some(Object::Module(module)) => module.id.clone(),
        _ => return malformed("TypeConstructor.module is not a Module"),
    };
    let Some(declaration) = vm.typing_registry.declaration_identity(&module_id, &name).cloned() else {
        return unsupported(format!(
            "TypeConstructor `{name}` has no stable declaration registered in this VM for its module"
        ));
    };
    let form = component(vm, head, &owner, "form")?;
    let is_trait = match expect_case(vm, form, "DeclarationForm")?.as_str() {
        "Trait" => true,
        "Class" | "Data" => false,
        other => return malformed(format!("unknown DeclarationForm case `{other}`")),
    };
    let arity = positionals_imm(vm, component(vm, head, &owner, "parameters")?, "TypeConstructor.parameters")?.len();
    Ok(Constructor { declaration, arity, is_trait })
}

/// Builds the runtime form of a nominal head applied to `arguments`.
///
/// An empty argument list is the bare nominal, matching the reifier, which
/// reports a bare nominal of a generic declaration as `Applied(C, [])`.
fn applied(vm: &mut VM, constructor: &Constructor, arguments: &[Value], depth: usize) -> Projected<RuntimeTypeRef> {
    if arguments.is_empty() {
        return nominal(vm, &constructor.declaration);
    }
    if arguments.len() != constructor.arity {
        return malformed(format!(
            "type constructor expects {} arguments but the descriptor applies {}",
            constructor.arity,
            arguments.len()
        ));
    }
    let mut projected = Vec::with_capacity(arguments.len());
    for argument in arguments {
        projected.push(RuntimeStaticArgument::Term(project(vm, *argument, depth)?));
    }
    let origin = nominal(vm, &constructor.declaration)?;
    Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
        origin,
        arguments: projected.into(),
    }))
}

/// Runtime form of the bare nominal `declaration`.
///
/// Prefers the runtime class bound to the declaration; a declaration with no
/// runtime class reuses a metadata nominal node of exactly that declaration.
fn nominal(vm: &mut VM, declaration: &StableDeclarationRef) -> Projected<RuntimeTypeRef> {
    if let Some(class) = bound_class(vm, declaration) {
        return Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class }));
    }
    find_metadata_node(
        vm,
        |form| matches!(form, TypeNode::Nominal { declaration: candidate } if candidate == declaration),
    )
    .map_or_else(|| unsupported("nominal declaration has neither a runtime class nor a loaded metadata node"), Ok)
}

/// Runtime class bound to `declaration`, accepted only when the binding is
/// bidirectional so the overlay nominal projects back to the same declaration.
fn bound_class(vm: &VM, declaration: &StableDeclarationRef) -> Option<ClassId> {
    let class = vm.typing_registry.resolve_nominal(declaration)?;
    (vm.typing_registry.declaration_for_nominal(class) == Some(declaration)).then_some(class)
}

/// Stable declaration of the Universe metaclass type `Meta` (`universe.type.type`).
fn meta_declaration(vm: &VM) -> Projected<StableDeclarationRef> {
    let module = universe_declaration(&["type", "type"], "Meta").module;
    vm.typing_registry
        .declaration_identity(&module, "Meta")
        .cloned()
        .map_or_else(|| unsupported("the Universe `Meta` declaration is not registered in this VM"), Ok)
}

/// Finds a loaded metadata node whose form satisfies `matches`.
fn find_metadata_node(vm: &VM, matches: impl Fn(&TypeNode) -> bool) -> Option<RuntimeTypeRef> {
    vm.typing_registry.pools().iter().enumerate().find_map(|(pool, loaded)| {
        loaded
            .bundle
            .types
            .iter()
            .position(|record| matches(&record.form))
            .map(|node| RuntimeTypeRef::Base {
                pool: MetadataPoolId(pool as u32),
                node: TypeNodeId(node as u32),
            })
    })
}

/// Like [`find_metadata_node`], reporting an absent form as unsupported.
fn metadata_node(vm: &VM, form: &str, matches: impl Fn(&TypeNode) -> bool) -> Projected<RuntimeTypeRef> {
    find_metadata_node(vm, matches).map_or_else(
        || unsupported(format!("{form} has no runtime type form: no loaded metadata node denotes it")),
        Ok,
    )
}

/// Projects a closed `RecordRowDescriptor` with only required fields.
fn record(vm: &mut VM, row: Value, depth: usize) -> Projected<RuntimeTypeRef> {
    let row_owner = descriptor_owner("RecordRowDescriptor");
    let tail = component(vm, row, &row_owner, "tail")?;
    match expect_case(vm, tail, "RowTail")?.as_str() {
        "Closed" => {}
        "Open" => return unsupported("open record rows have no exact runtime type form"),
        other => return malformed(format!("unknown RowTail case `{other}`")),
    }
    let fields = positionals(vm, component(vm, row, &row_owner, "fields")?, "record fields")?;
    let field_owner = descriptor_owner("RecordFieldDescriptor");
    let presence_owner = universe_declaration(&["reflect", "structural"], "Presence");
    let mut projected = Vec::with_capacity(fields.len());
    for field in fields {
        let presence = component(vm, field, &field_owner, "presence")?;
        match case_of(vm, presence, &presence_owner).as_deref() {
            Some("Required") => {}
            Some("Optional") => return unsupported("optional record fields have no exact runtime type form"),
            _ => return malformed("RecordFieldDescriptor.presence is not a Presence"),
        }
        let key = field_key(vm, component(vm, field, &field_owner, "key")?)?;
        let ty = project(vm, component(vm, field, &field_owner, "type")?, depth)?;
        projected.push(RuntimeRecordField { key, ty });
    }
    Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Record(projected.into())))
}

/// Reads a record field key value (`Symbol`, `String`, `Int`, or `Bool`).
fn field_key(vm: &VM, key: Value) -> Projected<FieldKey> {
    if key.symbol_value().is_some() {
        return Ok(FieldKey::symbol(symbol_text(vm, key, "field key")?.as_ref()));
    }
    if let Some(flag) = key.as_bool() {
        return Ok(FieldKey::bool(flag));
    }
    if let Some(small) = key.as_int() {
        return Ok(FieldKey::int(StaticInt::Small(small)));
    }
    if let Some(text) = key.as_obj().and_then(|object| vm.heap.as_string(object)) {
        return Ok(FieldKey::string(text.as_str()));
    }
    malformed("record field key is not a Symbol, String, Int, or Bool")
}

/// Projects a monomorphic, non-const callable with authenticated rest roles.
pub(crate) fn callable(vm: &mut VM, signature: Value, depth: usize) -> Projected<RuntimeTypeRef> {
    let owner = descriptor_owner("CallableSignature");
    if !positionals(vm, component(vm, signature, &owner, "generics")?, "callable generics")?.is_empty() {
        return unsupported("generic callable types have no exact runtime type form");
    }
    match component(vm, signature, &owner, "isConst")?.as_bool() {
        Some(false) => {}
        Some(true) => return unsupported("const callable types have no exact runtime type form"),
        None => return malformed("CallableSignature.isConst is not a Bool"),
    }
    let parameters = positionals(vm, component(vm, signature, &owner, "parameters")?, "callable parameters")?;
    let mut projected = Vec::with_capacity(parameters.len());
    for parameter in parameters {
        let (label, ty) = match expect_case(vm, parameter, "ParameterDescriptor")?.as_str() {
            "Positional" => (None, payload(vm, parameter, 0, "Positional")?),
            "Labeled" => (
                Some(symbol_text(vm, payload(vm, parameter, 0, "Labeled")?, "parameter label")?),
                payload(vm, parameter, 1, "Labeled")?,
            ),
            "Rest" => {
                use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
                let kind = payload(vm, parameter, 0, "Rest")?;
                let mode = match expect_case(vm, kind, "RestKind")?.as_str() {
                    "Positional" => M::Positional,
                    "Labeled" => M::Labeled,
                    "Complete" => M::Complete,
                    _ => return malformed("unknown RestKind"),
                };
                let contract = payload(vm, parameter, 1, "Rest")?;
                let (role, ty) = match expect_case(vm, contract, "RestContractDescriptor")?.as_str() {
                    "Unconstrained" => (R::Unconstrained, metadata_node(vm, "Top", |form| matches!(form, TypeNode::Any))?),
                    "Element" => (R::Element, project(vm, payload(vm, contract, 0, "Element")?, depth)?),
                    "Lane" => (R::Lane, project(vm, payload(vm, contract, 0, "Lane")?, depth)?),
                    _ => return malformed("unknown RestContractDescriptor"),
                };
                if role == R::Lane
                    && !crate::typing::environment::runtime_rest_capture_shape(ty, &vm.runtime_typing_context, &vm.typing_registry).is_some_and(|shape| {
                        (mode != M::Positional || shape.labels.is_empty() && !shape.labeled_open)
                            && (mode != M::Labeled || shape.positional_count == 0 && !shape.positional_open)
                    })
                {
                    return unsupported("rest lane has no compatible concrete Pack representation");
                }
                projected.push(RuntimeCallableParameter {
                    label: None,
                    ty,
                    rest: true,
                    rest_mode: Some(mode),
                    rest_value: Some(role),
                });
                continue;
            }
            "Assigned" => return unsupported("assigned-value parameters have no runtime callable type form"),
            other => return malformed(format!("unknown ParameterDescriptor case `{other}`")),
        };
        projected.push(RuntimeCallableParameter {
            label,
            ty: project(vm, ty, depth)?,
            rest: false,
            rest_mode: None,
            rest_value: None,
        });
    }
    // Validate the complete ordered parameter layout, including split
    // captures and duplicate labels, before interning a callable.
    if projected.iter().any(|p| p.rest) {
        let domain = domain_for_parameters("call", &projected).ok_or_else(|| DescriptorProjectError::Malformed("invalid rest callable layout".into()))?;
        if !domain.matches_parameter_layout(projected.iter().map(parameter_shape)) {
            return malformed("invalid rest callable layout");
        }
    }
    let return_type = project(vm, component(vm, signature, &owner, "result")?, depth)?;
    Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
        parameters: projected.into(),
        return_type,
    }))
}

fn routes_owner(name: &str) -> DeclarationId {
    universe_declaration(&["reflect", "routes"], name)
}

fn parameter_shape(p: &RuntimeCallableParameter) -> (Option<&str>, Option<RestParameterShape>) {
    use RestParameterShape as S;
    use telos_type_meta::declaration::RestModeRef as M;
    (
        p.label.as_deref(),
        match (p.exact_rest_mode(), p.rest_value) {
            (Some(M::None), None) => Some(S::Fixed),
            (Some(M::Positional), Some(_)) => Some(S::Positional),
            (Some(M::Labeled), Some(_)) => Some(S::Labeled),
            (Some(M::Complete), Some(_)) => Some(S::Complete),
            _ => None,
        },
    )
}

fn domain_for_parameters(base: &str, parameters: &[RuntimeCallableParameter]) -> Option<SelectorDomain> {
    use telos_type_meta::declaration::RestModeRef as M;
    let mut labels = std::collections::HashSet::new();
    let mut slots = Vec::new();
    for p in parameters.iter().filter(|p| !p.rest) {
        slots.push(match &p.label {
            Some(label) if labels.insert(label) => SelectorSlot::Label(label.to_string()),
            Some(_) => return None,
            None => SelectorSlot::Positional,
        });
    }
    let fixed = Selector::new(SelectorBase::Named(base.into()), SelectorKind::Method, slots.into_boxed_slice()).ok()?;
    let pos = parameters.iter().any(|p| matches!(p.exact_rest_mode(), Some(M::Positional | M::Complete)));
    let lab = parameters.iter().any(|p| matches!(p.exact_rest_mode(), Some(M::Labeled | M::Complete)));
    SelectorDomain::try_with_rest(fixed, pos, lab).ok()
}

pub(crate) fn rest_route_domain(vm: &VM, route: Value) -> Projected<SelectorDomain> {
    let route_owner = routes_owner("DispatchRoute");
    if case_of(vm, route, &route_owner).as_deref() != Some("RestMethod") {
        return malformed("RestSurfaceEntry.route is not DispatchRoute.RestMethod");
    }
    let base = symbol_text(vm, payload(vm, route, 0, "RestMethod")?, "RestMethod base")?;
    let shape = payload(vm, route, 1, "RestMethod")?;
    let shape_owner = routes_owner("ParameterShape");
    let count = component(vm, shape, &shape_owner, "positionalCount")?
        .as_int()
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| DescriptorProjectError::Malformed("ParameterShape.positionalCount is not a non-negative Int".into()))?;
    let lane_owner = routes_owner("LaneTail");
    let positional_open = match case_of(vm, component(vm, shape, &shape_owner, "positionalTail")?, &lane_owner).as_deref() {
        Some("Open") => true,
        Some("Closed") => false,
        _ => return malformed("ParameterShape.positionalTail is not a LaneTail"),
    };
    let labeled_open = match case_of(vm, component(vm, shape, &shape_owner, "labeledTail")?, &lane_owner).as_deref() {
        Some("Open") => true,
        Some("Closed") => false,
        _ => return malformed("ParameterShape.labeledTail is not a LaneTail"),
    };
    let labels = positionals_imm(vm, component(vm, shape, &shape_owner, "labels")?, "ParameterShape.labels")?
        .into_iter()
        .map(|label| symbol_text(vm, label, "ParameterShape label").map(|text| SelectorSlot::Label(text.into_string())))
        .collect::<Projected<Vec<_>>>()?;

    if !(positional_open || labeled_open) || count.checked_add(labels.len()).is_none_or(|len| len > u8::MAX as usize) {
        return malformed("invalid RestMethod lane count");
    }
    let mut slots = vec![SelectorSlot::Positional; count];
    slots.extend(labels);
    let fixed = Selector::new(SelectorBase::Named(base.into_string()), SelectorKind::Method, slots.into_boxed_slice())
        .map_err(|error| DescriptorProjectError::Malformed(error.to_string()))?;
    let domain = SelectorDomain::try_with_rest(fixed, positional_open, labeled_open).map_err(|error| DescriptorProjectError::Malformed(error.to_string()))?;
    SurfaceRestDomain::declared(domain.clone()).map_err(|error| DescriptorProjectError::Malformed(error.to_string()))?;
    Ok(domain)
}

/// Projects a `SurfaceDescriptor` value into `RuntimeOverlayTypeNode::Surface`.
pub(crate) fn surface(vm: &mut VM, surface_val: Value, depth: usize) -> Projected<RuntimeTypeRef> {
    let surface_owner = routes_owner("SurfaceDescriptor");
    let tail_val = component(vm, surface_val, &surface_owner, "tail")?;
    let closed = match expect_case(vm, tail_val, "RowTail")?.as_str() {
        "Closed" => true,
        "Open" => false,
        other => return malformed(format!("unknown RowTail case `{other}`")),
    };
    let presence_owner = universe_declaration(&["reflect", "structural"], "Presence");
    let entry_owner = routes_owner("SurfaceEntry");
    let route_owner = routes_owner("RouteDescriptor");
    let rest_owner = routes_owner("RestSurfaceEntry");

    let entry_vals = positionals(vm, component(vm, surface_val, &surface_owner, "entries")?, "SurfaceDescriptor.entries")?;
    let mut entries = Vec::with_capacity(entry_vals.len());
    for entry_val in entry_vals {
        let selector_val = component(vm, entry_val, &entry_owner, "selector")?;
        let selector = vm
            .decode_selector_value(selector_val)
            .ok_or_else(|| DescriptorProjectError::Malformed("SurfaceEntry.selector is not a Selector".into()))?
            .encode()
            .into_boxed_str();
        let optional = match case_of(vm, component(vm, entry_val, &entry_owner, "presence")?, &presence_owner).as_deref() {
            Some("Required") => false,
            Some("Optional") => true,
            _ => return malformed("SurfaceEntry.presence is not a Presence"),
        };
        let routable = component(vm, entry_val, &entry_owner, "routable")?
            .as_bool()
            .ok_or_else(|| DescriptorProjectError::Malformed("SurfaceEntry.routable is not a Bool".into()))?;
        let is_final = component(vm, entry_val, &entry_owner, "isFinal")?
            .as_bool()
            .ok_or_else(|| DescriptorProjectError::Malformed("SurfaceEntry.isFinal is not a Bool".into()))?;
        let routes = positionals(vm, component(vm, entry_val, &entry_owner, "routes")?, "SurfaceEntry.routes")?;
        let mut arms = Vec::with_capacity(routes.len());
        for route_val in routes {
            let sig_val = component(vm, route_val, &route_owner, "signature")?;
            let signature = callable(vm, sig_val, depth)?;
            let (parameters, _) = crate::typing::environment::runtime_surface_callable_parts(signature, &vm.runtime_typing_context, &vm.typing_registry)
                .ok_or_else(|| DescriptorProjectError::Malformed("missing exact callable contract".into()))?;
            if parameters.iter().any(|p| p.rest) {
                return malformed("exact surface entry contains a rest signature");
            }
            arms.push(RuntimeSurfaceRouteArm { signature, is_final, routable });
        }
        entries.push(RuntimeSurfaceEntry {
            selector,
            optional,
            arms: arms.into_boxed_slice(),
        });
    }

    let rest_vals = positionals(vm, component(vm, surface_val, &surface_owner, "restEntries")?, "SurfaceDescriptor.restEntries")?;
    let mut rest_entries = Vec::with_capacity(rest_vals.len());
    for rest_val in rest_vals {
        let route_val = component(vm, rest_val, &rest_owner, "route")?;
        let domain = rest_route_domain(vm, route_val)?;
        let optional = match case_of(vm, component(vm, rest_val, &rest_owner, "presence")?, &presence_owner).as_deref() {
            Some("Required") => false,
            Some("Optional") => true,
            _ => return malformed("RestSurfaceEntry.presence is not a Presence"),
        };
        let routable = component(vm, rest_val, &rest_owner, "routable")?
            .as_bool()
            .ok_or_else(|| DescriptorProjectError::Malformed("RestSurfaceEntry.routable is not a Bool".into()))?;
        let is_final = component(vm, rest_val, &rest_owner, "isFinal")?
            .as_bool()
            .ok_or_else(|| DescriptorProjectError::Malformed("RestSurfaceEntry.isFinal is not a Bool".into()))?;
        let decl_val = component(vm, rest_val, &rest_owner, "declaration")?;
        let sig_val = component(vm, decl_val, &route_owner, "signature")?;
        let signature = callable(vm, sig_val, depth)?;
        let (parameters, _) = crate::typing::environment::runtime_surface_callable_parts(signature, &vm.runtime_typing_context, &vm.typing_registry)
            .ok_or_else(|| DescriptorProjectError::Malformed("missing rest callable contract".into()))?;
        if !domain.matches_parameter_layout(parameters.iter().map(parameter_shape)) {
            return malformed("RestMethod shape disagrees with callable layout");
        }
        let domain = SurfaceRestDomain::declared(domain).map_err(|error| DescriptorProjectError::Malformed(error.to_string()))?;
        let arm = RuntimeSurfaceRouteArm { signature, is_final, routable };
        if let Some(entry) = rest_entries.iter_mut().find(|entry: &&mut RuntimeSurfaceRestEntry| entry.domain == domain) {
            if entry.optional != optional {
                return malformed("inconsistent rest route presence");
            }
            let mut arms = entry.arms.to_vec();
            if !arms.contains(&arm) {
                arms.push(arm);
            }
            entry.arms = arms.into_boxed_slice();
        } else {
            rest_entries.push(RuntimeSurfaceRestEntry {
                domain,
                optional,
                arms: Box::new([arm]),
            });
        }
    }

    entries.sort_by(|a, b| a.selector.cmp(&b.selector));
    if entries.windows(2).any(|pair| pair[0].selector == pair[1].selector) {
        return malformed("duplicate exact surface entry");
    }
    rest_entries.sort_by(|a, b| a.domain.cmp(&b.domain));
    Ok(vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Surface(RuntimeSurfaceRow {
        is_recursive: false,
        entries: entries.into_boxed_slice(),
        rest_entries: rest_entries.into_boxed_slice(),
        closed,
    })))
}

#[cfg(test)]
mod tests {
    use super::{DescriptorProjectError, project_type_descriptor};
    use crate::primitive::route_reflection::{construct_variant, positional_pack, universe_declaration};
    use crate::typing::descriptor_materialize::reify_runtime_type;
    use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
    use crate::typing::identity::equivalent;
    use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeRecordField, RuntimeStaticArgument, RuntimeTupleElement};
    use crate::vm::VM;
    use telos_semantic::field_key::FieldKey;
    use telos_type_meta::type_node::TypeNodeId;

    /// Reifies `ty`, projects the descriptor back, and checks exact identity.
    /// Returns `false` when the reifier itself rejects `ty`.
    fn round_trips(vm: &mut VM, ty: RuntimeTypeRef) -> bool {
        let Ok(descriptor) = reify_runtime_type(vm, ty) else { return false };
        vm.stack.push(descriptor);
        let projected = project_type_descriptor(vm, descriptor);
        vm.stack.pop();
        let projected = match projected {
            Ok(projected) => projected,
            Err(DescriptorProjectError::Unsupported(_)) => return false,
            Err(error) => panic!("{ty:?} reified but did not project: {error}"),
        };
        let is_legacy_pack_to_tuple = matches!(
            ty,
            RuntimeTypeRef::Base { pool, node }
                if vm.typing_registry.get_pool(pool).is_some_and(|p| matches!(p.bundle.types[node.0 as usize].form, telos_type_meta::type_node::TypeNode::Pack(_)))
        ) && matches!(
            projected,
            RuntimeTypeRef::Overlay(id)
                if matches!(vm.runtime_typing_context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::Tuple(_) | RuntimeOverlayTypeNode::OpenTuple { .. }))
        );
        let same = is_legacy_pack_to_tuple
            || equivalent(&vm.runtime_typing_context, &vm.typing_registry, ty, projected)
            || crate::typing::relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, ty, projected) == Some(true)
            || (crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, ty, projected) == Some(true)
                && crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, projected, ty) == Some(true));
        assert!(
            same,
            "{ty:?} projected to a non-equivalent {projected:?}; source={:?}; projected={:?}",
            match ty {
                RuntimeTypeRef::Base { pool, node } => vm.typing_registry.get_pool(pool).map(|p| format!("{:?}", p.bundle.types[node.0 as usize].form)),
                RuntimeTypeRef::Overlay(id) => vm.runtime_typing_context.overlay.type_node(id).map(|node| format!("{node:?}")),
            },
            match projected {
                RuntimeTypeRef::Base { pool, node } => vm.typing_registry.get_pool(pool).map(|p| format!("{:?}", p.bundle.types[node.0 as usize].form)),
                RuntimeTypeRef::Overlay(id) => vm.runtime_typing_context.overlay.type_node(id).map(|node| format!("{node:?}")),
            }
        );
        true
    }

    fn some_nominal_classes(vm: &VM) -> Vec<crate::heap::ClassId> {
        let classes = &vm.universe.classes;
        [classes.object_class, classes.any_class]
            .into_iter()
            .filter(|class| vm.typing_registry.declaration_for_nominal(*class).is_some())
            .collect()
    }

    #[test]
    fn every_reifiable_metadata_type_round_trips() {
        let mut vm = VM::new();
        let mut checked = 0;
        for pool in 0..vm.typing_registry.pool_count() {
            let count = vm.typing_registry.pools()[pool].bundle.types.len();
            for node in 0..count {
                let ty = RuntimeTypeRef::Base {
                    pool: MetadataPoolId(pool as u32),
                    node: TypeNodeId(node as u32),
                };
                if round_trips(&mut vm, ty) {
                    checked += 1;
                }
            }
        }
        assert!(checked > 0, "no metadata type was reifiable");
    }

    #[test]
    fn closed_and_open_pack_descriptors_canonicalize_to_tuple_descriptors() {
        use crate::typing::overlay::RuntimePackRemainder as Tail;
        let mut vm = VM::new();
        let class = some_nominal_classes(&vm)[0];
        let overlay = &mut vm.runtime_typing_context.overlay;
        let ty = overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class });
        let entries = Box::new([
            RuntimeTupleElement { label: None, ty },
            RuntimeTupleElement {
                label: Some("named".into()),
                ty,
            },
        ]);
        let pack_closed = overlay.type_ref(RuntimeOverlayTypeNode::Pack(entries.clone()));
        let tuple_closed = overlay.type_ref(RuntimeOverlayTypeNode::Tuple(entries.clone()));
        let pack_open = overlay.type_ref(RuntimeOverlayTypeNode::OpenPack {
            elements: entries.clone(),
            positional_remainder: Tail::Typed(ty),
            labeled_remainder: Tail::Unconstrained,
        });
        let tuple_open = overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: entries,
            positional_remainder: Tail::Typed(ty),
            labeled_remainder: Tail::Unconstrained,
        });
        let pack_empty = overlay.type_ref(RuntimeOverlayTypeNode::Pack(Box::new([])));
        let tuple_empty = overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([])));

        for (pack, expected_tuple) in [(pack_closed, tuple_closed), (pack_open, tuple_open), (pack_empty, tuple_empty)] {
            let descriptor = reify_runtime_type(&mut vm, pack).unwrap();
            let variant = vm.runtime_variant_of(descriptor).unwrap();
            assert_eq!(vm.adt_registry.variant_descriptor(variant).unwrap().semantic_id.selector.name(), Some("Tuple"));
            vm.stack.push(descriptor);
            let projected = project_type_descriptor(&mut vm, descriptor).unwrap();
            vm.stack.pop();
            assert!(
                equivalent(&vm.runtime_typing_context, &vm.typing_registry, expected_tuple, projected),
                "Pack must canonicalize to equivalent Tuple descriptor"
            );
        }
    }

    #[test]
    fn complete_tuple_descriptors_round_trip_and_reject_malformed_shapes() {
        use crate::typing::overlay::RuntimePackRemainder as Tail;
        let mut vm = VM::new();
        let classes = some_nominal_classes(&vm);
        let a = vm
            .runtime_typing_context
            .overlay
            .type_ref(RuntimeOverlayTypeNode::Nominal { class: classes[0] });
        let b = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: *classes.last().unwrap(),
        });
        let any_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
        let unit_ty = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Unit".into()));
        let closed_pos = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: a },
            RuntimeTupleElement { label: None, ty: b },
        ])));
        let closed_mixed = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: a },
            RuntimeTupleElement {
                label: Some("name".into()),
                ty: b,
            },
            RuntimeTupleElement {
                label: Some("ready".into()),
                ty: a,
            },
        ])));
        let open_pos = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([RuntimeTupleElement { label: None, ty: a }]),
            positional_remainder: Tail::Typed(b),
            labeled_remainder: Tail::None,
        });
        let open_lab = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([RuntimeTupleElement {
                label: Some("name".into()),
                ty: b,
            }]),
            positional_remainder: Tail::None,
            labeled_remainder: Tail::Typed(any_ty),
        });
        let open_both_unconstrained = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([]),
            positional_remainder: Tail::Unconstrained,
            labeled_remainder: Tail::Unconstrained,
        });
        let open_both_any = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([]),
            positional_remainder: Tail::Typed(any_ty),
            labeled_remainder: Tail::Typed(any_ty),
        });
        for ty in [unit_ty, closed_pos, closed_mixed, open_pos, open_lab, open_both_unconstrained, open_both_any] {
            assert!(round_trips(&mut vm, ty), "Tuple shape must round-trip through TypeDescriptor.Tuple");
        }
        let d_unconstrained = reify_runtime_type(&mut vm, open_both_unconstrained).unwrap();
        let d_any = reify_runtime_type(&mut vm, open_both_any).unwrap();
        assert!(
            !vm.semantic_same(d_unconstrained, d_any).unwrap(),
            "Typed(Any) and Unconstrained tails must stay distinct"
        );
    }

    #[test]
    fn overlay_composites_round_trip() {
        let mut vm = VM::new();
        let classes = some_nominal_classes(&vm);
        assert!(!classes.is_empty(), "no Universe class has a stable declaration");
        let overlay = &mut vm.runtime_typing_context.overlay;
        let a = overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: classes[0] });
        let b = overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
            class: *classes.last().unwrap(),
        });
        let union = overlay.type_ref(RuntimeOverlayTypeNode::Union(Box::new([a, b])));
        let intersection = overlay.type_ref(RuntimeOverlayTypeNode::Intersection(Box::new([a, b])));
        let tuple = overlay.type_ref(RuntimeOverlayTypeNode::Tuple(Box::new([
            RuntimeTupleElement { label: None, ty: a },
            RuntimeTupleElement { label: None, ty: union },
        ])));
        let record = overlay.type_ref(RuntimeOverlayTypeNode::Record(Box::new([
            RuntimeRecordField {
                key: FieldKey::symbol("x"),
                ty: a,
            },
            RuntimeRecordField {
                key: FieldKey::string("y z"),
                ty: tuple,
            },
            RuntimeRecordField {
                key: FieldKey::bool(true),
                ty: b,
            },
        ])));
        let callable = overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([
                RuntimeCallableParameter {
                    label: None,
                    ty: record,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
                RuntimeCallableParameter {
                    label: Some("named".into()),
                    ty: union,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
            ]),
            return_type: tuple,
        });
        for ty in [a, b, union, intersection, tuple, record, callable] {
            assert!(round_trips(&mut vm, ty), "{ty:?} should be reifiable");
        }
    }

    #[test]
    fn declared_rest_descriptors_round_trip_exact_lanes_roles_and_arms() {
        use crate::typing::overlay::{RuntimePackRemainder as Tail, RuntimeSurfaceRestEntry, RuntimeSurfaceRouteArm, RuntimeSurfaceRow};
        use telos_common::selector::{Selector, SelectorDomain, SurfaceRestDomain};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
        let mut vm = VM::new();
        let class = some_nominal_classes(&vm)[0];
        let any = super::find_metadata_node(&vm, |form| matches!(form, telos_type_meta::type_node::TypeNode::Any)).expect("canonical Any");
        let overlay = &mut vm.runtime_typing_context.overlay;
        let ty = overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class });
        let pack = overlay.type_ref(RuntimeOverlayTypeNode::OpenTuple {
            elements: Box::new([RuntimeTupleElement { label: None, ty }]),
            positional_remainder: Tail::Typed(ty),
            labeled_remainder: Tail::None,
        });
        let fixed = |label: Option<&str>| RuntimeCallableParameter {
            label: label.map(Into::into),
            ty,
            rest: false,
            rest_mode: None,
            rest_value: None,
        };
        let capture = |mode, role, ty| RuntimeCallableParameter {
            label: None,
            ty,
            rest: true,
            rest_mode: Some(mode),
            rest_value: Some(role),
        };
        let element = overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([
                fixed(None),
                capture(M::Positional, R::Element, pack),
                fixed(Some("mode")),
                capture(M::Labeled, R::Unconstrained, any),
            ]),
            return_type: ty,
        });
        let lane = overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([
                fixed(None),
                capture(M::Positional, R::Lane, pack),
                fixed(Some("mode")),
                capture(M::Labeled, R::Element, ty),
            ]),
            return_type: ty,
        });
        let domain = SurfaceRestDomain::declared(SelectorDomain::with_rest(Selector::try_decode_exact("collect(_,mode)").unwrap(), true, true)).unwrap();
        let row = RuntimeSurfaceRow {
            is_recursive: false,
            closed: true,
            entries: Box::new([]),
            rest_entries: Box::new([RuntimeSurfaceRestEntry {
                domain: domain.clone(),
                optional: false,
                arms: Box::new([
                    RuntimeSurfaceRouteArm {
                        signature: element,
                        is_final: false,
                        routable: true,
                    },
                    RuntimeSurfaceRouteArm {
                        signature: lane,
                        is_final: true,
                        routable: false,
                    },
                ]),
            }]),
        };
        let surface = overlay.type_ref(RuntimeOverlayTypeNode::Surface(row));
        for callable in [element, lane] {
            assert!(round_trips(&mut vm, callable), "rest callable must round trip");
        }
        let descriptor = reify_runtime_type(&mut vm, surface).expect("declared rest surface reifies");
        vm.stack.push(descriptor);
        let projected = project_type_descriptor(&mut vm, descriptor).expect("declared rest surface projects");
        let RuntimeTypeRef::Overlay(projected) = projected else {
            panic!("expected overlay surface");
        };
        let Some(RuntimeOverlayTypeNode::Surface(row)) = vm.runtime_typing_context.overlay.type_node(projected) else {
            panic!("expected surface");
        };
        assert_eq!(row.rest_entries.len(), 1);
        let entry = &row.rest_entries[0];
        assert_eq!(entry.domain, domain);
        assert_eq!(entry.arms.len(), 2);
        for (actual, expected) in entry.arms.iter().zip([element, lane]) {
            assert!(
                equivalent(&vm.runtime_typing_context, &vm.typing_registry, actual.signature, expected)
                    || crate::typing::relation::canonical_type_eq(&vm.runtime_typing_context, &vm.typing_registry, actual.signature, expected) == Some(true)
            );
        }
        assert!(!entry.arms[0].is_final && entry.arms[0].routable);
        assert!(entry.arms[1].is_final && !entry.arms[1].routable);
        vm.stack.pop();
    }

    #[test]
    fn generic_application_keeps_its_arguments() {
        let mut vm = VM::new();
        let Some(meta) = super::meta_declaration(&vm).ok().and_then(|declaration| super::bound_class(&vm, &declaration)) else {
            return;
        };
        let classes = some_nominal_classes(&vm);
        let overlay = &mut vm.runtime_typing_context.overlay;
        let origin = overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: meta });
        let instance = overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class: classes[0] });
        let applied = overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([RuntimeStaticArgument::Term(instance)]),
        });
        assert!(round_trips(&mut vm, applied));
    }

    #[test]
    fn intersection_descriptor_rejects_non_descriptor_members() {
        let mut vm = VM::new();
        let members = positional_pack(&mut vm, vec![crate::value::Value::int(3)]).expect("construct malformed member pack");
        vm.stack.push(members);
        let owner = universe_declaration(&["reflect", "type_descriptor"], "TypeDescriptor");
        let descriptor = construct_variant(&mut vm, &owner, "Intersection", vec![members]).expect("construct intersection descriptor");
        vm.stack.push(descriptor);

        let error = project_type_descriptor(&mut vm, descriptor).expect_err("Int is not a valid intersection descriptor member");
        assert!(matches!(error, DescriptorProjectError::Malformed(_)), "{error}");

        vm.stack.pop();
        vm.stack.pop();
    }

    #[test]
    fn non_descriptor_values_are_malformed() {
        let mut vm = VM::new();
        let error = project_type_descriptor(&mut vm, crate::value::Value::int(3)).expect_err("an Int is not a TypeDescriptor");
        assert!(matches!(error, DescriptorProjectError::Malformed(_)), "{error}");
    }
}
