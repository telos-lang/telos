//! Small, bounded projections over validated metadata and context overlays.

use crate::heap::{ClassId, Heap};
use crate::typing::context::TypingContextData;
use crate::typing::handle::{RuntimeKindRef, RuntimeOverlayTypeId, RuntimeTypeRef};
use crate::typing::overlay::{RuntimeCallKeyPack, RuntimeOverlayKindNode, RuntimeOverlayTypeNode, RuntimeStaticArgument};
use crate::typing::registry::RuntimeTypingRegistry;
use crate::universe::Universe;
use telos_type_meta::type_node::TypeNode;

const MAX_DISPLAY_DEPTH: usize = 64;

pub fn overlay_node(context: &TypingContextData, handle: RuntimeTypeRef) -> Option<&RuntimeOverlayTypeNode> {
    match handle {
        RuntimeTypeRef::Overlay(id) => context.overlay.type_node(id),
        RuntimeTypeRef::Base { .. } => None,
    }
}

pub fn children(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<Vec<RuntimeTypeRef>> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Nominal { .. } => Some(Vec::new()),
            RuntimeOverlayTypeNode::ExactCase { enum_type, .. } => Some(vec![*enum_type]),
            RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                let mut children = Vec::with_capacity(arguments.len() + 1);
                children.push(*origin);
                for argument in arguments.iter() {
                    match argument {
                        RuntimeStaticArgument::Term(ty) => children.push(*ty),
                        RuntimeStaticArgument::RecordRow(row) => children.extend(row.fields.iter().map(|field| field.ty)),
                        RuntimeStaticArgument::DynamicType | RuntimeStaticArgument::ValueParameter(_) | RuntimeStaticArgument::Value { .. } => {}
                    }
                }
                Some(children)
            }
            RuntimeOverlayTypeNode::Union(members) | RuntimeOverlayTypeNode::Intersection(members) => Some(members.to_vec()),
            RuntimeOverlayTypeNode::TypePack(elements) => Some(elements.to_vec()),
            RuntimeOverlayTypeNode::LabeledTypePack(elements) => Some(elements.iter().map(|element| element.element).collect()),
            RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => Some(vec![*positionals, *labeled]),
            RuntimeOverlayTypeNode::Tuple(elements) | RuntimeOverlayTypeNode::Pack(elements) => Some(elements.iter().map(|element| element.ty).collect()),
            RuntimeOverlayTypeNode::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            }
            | RuntimeOverlayTypeNode::OpenPack {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                let mut children = elements.iter().map(|element| element.ty).collect::<Vec<_>>();
                for remainder in [positional_remainder, labeled_remainder] {
                    if let crate::typing::overlay::RuntimePackRemainder::Typed(ty) = remainder {
                        children.push(*ty);
                    }
                }
                Some(children)
            }
            RuntimeOverlayTypeNode::Record(fields) => Some(fields.iter().map(|f| f.ty).collect()),
            RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                let mut children: Vec<_> = fields.iter().map(|f| f.ty).collect();
                match remainder {
                    crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type } => {
                        if let Some(k) = key_type {
                            children.push(*k);
                        }
                    }
                    crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type, value_type } => {
                        if let Some(k) = key_type {
                            children.push(*k);
                        }
                        children.push(*value_type);
                    }
                }
                Some(children)
            }
            RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                let mut children = parameters.iter().map(|parameter| parameter.ty).collect::<Vec<_>>();
                children.push(*return_type);
                Some(children)
            }
            RuntimeOverlayTypeNode::TypeLambda { body, .. } => Some(vec![*body]),
            RuntimeOverlayTypeNode::Special(_) | RuntimeOverlayTypeNode::SelfType(_) => Some(Vec::new()),
            RuntimeOverlayTypeNode::CallKey(key) => {
                let mut children = vec![key.surface];
                children.extend(key.generics.iter().copied());
                match &key.pack {
                    RuntimeCallKeyPack::Caller(ty) => children.push(*ty),
                    RuntimeCallKeyPack::Lanes(lanes) => children.extend(lanes.iter().copied()),
                }
                children.push(key.result);
                Some(children)
            }
            RuntimeOverlayTypeNode::SurfaceOf(inner) => Some(vec![*inner]),
            RuntimeOverlayTypeNode::Surface(row) => {
                let mut children = Vec::new();
                for entry in row.entries.iter() {
                    children.extend(entry.arms.iter().map(|arm| arm.signature));
                }
                for rest in row.rest_entries.iter() {
                    children.extend(rest.arms.iter().map(|arm| arm.signature));
                }
                Some(children)
            }
            RuntimeOverlayTypeNode::SurfaceSelf(_) => Some(Vec::new()),
        },
        RuntimeTypeRef::Base { pool, node } => {
            let entry = &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form;
            match entry {
                TypeNode::Existential { trait_application, associated } => Some(
                    trait_application
                        .arguments
                        .iter()
                        .copied()
                        .chain(associated.iter().map(|binding| binding.ty))
                        .map(|node| RuntimeTypeRef::Base { pool, node })
                        .collect(),
                ),
                TypeNode::Applied { origin, arguments } => {
                    let mut children = Vec::with_capacity(arguments.len() + 1);
                    children.push(RuntimeTypeRef::Base { pool, node: *origin });
                    for argument in arguments.iter() {
                        match argument {
                            telos_type_meta::type_node::StaticArgumentRef::Term(node) => {
                                children.push(RuntimeTypeRef::Base { pool, node: *node });
                            }
                            telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                                children.extend(row.fields.iter().map(|field| RuntimeTypeRef::Base { pool, node: field.ty }));
                            }
                            telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => return None,
                            // Values carry no type term of their own; their types are reached through `static_arguments`.
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType | telos_type_meta::type_node::StaticArgumentRef::Value(_) => {}
                        }
                    }
                    Some(children)
                }
                TypeNode::Union(members) | TypeNode::Intersection(members) => {
                    Some(members.iter().map(|node| RuntimeTypeRef::Base { pool, node: *node }).collect())
                }
                TypeNode::Pack(pack) => {
                    let mut children = pack
                        .elements
                        .iter()
                        .map(|element| RuntimeTypeRef::Base { pool, node: element.ty })
                        .collect::<Vec<_>>();
                    for remainder in [pack.positional_remainder, pack.labeled_remainder] {
                        if let telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(node) = remainder {
                            children.push(RuntimeTypeRef::Base { pool, node });
                        }
                    }
                    Some(children)
                }
                _ => Some(Vec::new()),
            }
        }
    }
}

/// Returns the heterogeneous static arguments of an applied type.
///
/// Unlike [`arguments`], this projection preserves row arguments rather than
/// pretending they are proper type terms.
pub fn static_arguments(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<Vec<RuntimeStaticArgument>> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Applied { arguments, .. } => Some(arguments.to_vec()),
            _ => None,
        },
        RuntimeTypeRef::Base { pool, node } => {
            let TypeNode::Applied { arguments, .. } = &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form else {
                return None;
            };
            arguments
                .iter()
                .map(|argument| match argument {
                    telos_type_meta::type_node::StaticArgumentRef::Term(node) => Some(RuntimeStaticArgument::Term(RuntimeTypeRef::Base { pool, node: *node })),
                    telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                        Some(RuntimeStaticArgument::RecordRow(crate::typing::overlay::RuntimeRecordRow {
                            fields: row
                                .fields
                                .iter()
                                .map(|field| crate::typing::overlay::RuntimeRecordField {
                                    key: telos_semantic::metadata::stable_identity::from_field_key_ref(&field.key),
                                    ty: RuntimeTypeRef::Base { pool, node: field.ty },
                                })
                                .collect(),
                            tail: row.tail.clone(),
                        }))
                    }
                    telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => None,
                    telos_type_meta::type_node::StaticArgumentRef::DynamicType => Some(RuntimeStaticArgument::DynamicType),
                    telos_type_meta::type_node::StaticArgumentRef::Value(value) => Some(RuntimeStaticArgument::Value { pool, node: *value }),
                })
                .collect()
        }
    }
}

/// Returns proper type arguments, or `None` when an applied type contains a row argument.
pub fn arguments(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<Vec<RuntimeTypeRef>> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Applied { .. } => static_arguments(context, registry, handle)?
                .into_iter()
                .map(|argument| match argument {
                    RuntimeStaticArgument::Term(ty) => Some(ty),
                    RuntimeStaticArgument::RecordRow(_)
                    | RuntimeStaticArgument::DynamicType
                    | RuntimeStaticArgument::ValueParameter(_)
                    | RuntimeStaticArgument::Value { .. } => None,
                })
                .collect(),
            RuntimeOverlayTypeNode::Union(members) | RuntimeOverlayTypeNode::Intersection(members) => Some(members.to_vec()),
            RuntimeOverlayTypeNode::TypePack(elements) => Some(elements.to_vec()),
            RuntimeOverlayTypeNode::LabeledTypePack(elements) => Some(elements.iter().map(|element| element.element).collect()),
            RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled } => Some(vec![*positionals, *labeled]),
            RuntimeOverlayTypeNode::Nominal { .. } => Some(Vec::new()),
            RuntimeOverlayTypeNode::ExactCase { enum_type, .. } => arguments(context, registry, *enum_type),
            RuntimeOverlayTypeNode::Tuple(elements) | RuntimeOverlayTypeNode::Pack(elements) => Some(elements.iter().map(|element| element.ty).collect()),
            RuntimeOverlayTypeNode::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            }
            | RuntimeOverlayTypeNode::OpenPack {
                elements,
                positional_remainder,
                labeled_remainder,
            } => {
                let mut arguments = elements.iter().map(|element| element.ty).collect::<Vec<_>>();
                for remainder in [positional_remainder, labeled_remainder] {
                    if let crate::typing::overlay::RuntimePackRemainder::Typed(ty) = remainder {
                        arguments.push(*ty);
                    }
                }
                Some(arguments)
            }
            RuntimeOverlayTypeNode::Record(fields) => Some(fields.iter().map(|f| f.ty).collect()),
            RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder } => {
                let mut arguments: Vec<_> = fields.iter().map(|f| f.ty).collect();
                if let crate::typing::overlay::RuntimeRecordRemainder::Typed { value_type, .. } = remainder {
                    arguments.push(*value_type);
                }
                Some(arguments)
            }
            RuntimeOverlayTypeNode::Callable { parameters, .. } => Some(parameters.iter().map(|parameter| parameter.ty).collect()),
            RuntimeOverlayTypeNode::TypeLambda { .. }
            | RuntimeOverlayTypeNode::Special(_)
            | RuntimeOverlayTypeNode::SelfType(_)
            | RuntimeOverlayTypeNode::CallKey(_)
            | RuntimeOverlayTypeNode::SurfaceOf(_)
            | RuntimeOverlayTypeNode::Surface(_)
            | RuntimeOverlayTypeNode::SurfaceSelf(_) => Some(Vec::new()),
        },
        RuntimeTypeRef::Base { pool, node } => match &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
            TypeNode::Applied { .. } => static_arguments(context, registry, handle)?
                .into_iter()
                .map(|argument| match argument {
                    RuntimeStaticArgument::Term(ty) => Some(ty),
                    RuntimeStaticArgument::RecordRow(_)
                    | RuntimeStaticArgument::DynamicType
                    | RuntimeStaticArgument::ValueParameter(_)
                    | RuntimeStaticArgument::Value { .. } => None,
                })
                .collect(),
            TypeNode::Union(members) | TypeNode::Intersection(members) => Some(members.iter().map(|node| RuntimeTypeRef::Base { pool, node: *node }).collect()),
            TypeNode::Pack(pack) => Some(pack.elements.iter().map(|element| RuntimeTypeRef::Base { pool, node: element.ty }).collect()),
            _ => Some(Vec::new()),
        },
    }
}

fn class_constructor_arity(universe: &Universe, class: ClassId) -> usize {
    telos_native_meta::universe::UNIVERSE_TYPE_FORMS
        .iter()
        .find(|spec| universe.classes.resolve(spec.owner) == class)
        .map_or(0, |spec| spec.parameters.len())
}

fn base_constructor_arity(
    registry: &RuntimeTypingRegistry,
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::type_node::TypeNodeId,
) -> usize {
    let Some(loaded) = registry.get_pool(pool) else { return 0 };
    let Some(entry) = loaded.bundle.types.get(node.0 as usize) else { return 0 };
    match &entry.form {
        TypeNode::Nominal { declaration } => loaded
            .bundle
            .declarations
            .iter()
            .find(|record| record.declaration == *declaration)
            .and_then(|record| record.generic_signature)
            .and_then(|id| loaded.bundle.generic_signatures.get(id.0 as usize))
            .map_or(0, |signature| signature.parameters.len()),
        TypeNode::Applied { origin, .. } => base_constructor_arity(registry, pool, *origin),
        _ => 0,
    }
}

pub fn remaining_parameter_count(context: &TypingContextData, registry: &RuntimeTypingRegistry, universe: &Universe, handle: RuntimeTypeRef) -> usize {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id) {
            Some(RuntimeOverlayTypeNode::Nominal { class }) => class_constructor_arity(universe, *class),
            Some(RuntimeOverlayTypeNode::Applied { origin, arguments }) => {
                let arity = match origin {
                    RuntimeTypeRef::Overlay(origin_id) => match context.overlay.type_node(*origin_id) {
                        Some(RuntimeOverlayTypeNode::Nominal { class }) => class_constructor_arity(universe, *class),
                        Some(RuntimeOverlayTypeNode::Applied { .. }) => remaining_parameter_count(context, registry, universe, *origin) + arguments.len(),
                        _ => 0,
                    },
                    RuntimeTypeRef::Base { pool, node } => base_constructor_arity(registry, *pool, *node),
                };
                arity.saturating_sub(arguments.len())
            }
            Some(RuntimeOverlayTypeNode::ExactCase { .. })
            | Some(RuntimeOverlayTypeNode::Union(_))
            | Some(RuntimeOverlayTypeNode::Intersection(_))
            | Some(RuntimeOverlayTypeNode::Tuple(_))
            | Some(RuntimeOverlayTypeNode::OpenTuple { .. })
            | Some(RuntimeOverlayTypeNode::Pack(_))
            | Some(RuntimeOverlayTypeNode::TypePack(_))
            | Some(RuntimeOverlayTypeNode::LabeledTypePack(_))
            | Some(RuntimeOverlayTypeNode::CompleteTypePack { .. })
            | Some(RuntimeOverlayTypeNode::OpenPack { .. })
            | Some(RuntimeOverlayTypeNode::Record(_))
            | Some(RuntimeOverlayTypeNode::AnonymousRecord { .. })
            | Some(RuntimeOverlayTypeNode::Callable { .. })
            | Some(RuntimeOverlayTypeNode::TypeLambda { .. })
            | Some(RuntimeOverlayTypeNode::Special(_))
            | Some(RuntimeOverlayTypeNode::SelfType(_))
            | Some(RuntimeOverlayTypeNode::CallKey(_))
            | Some(RuntimeOverlayTypeNode::SurfaceOf(_))
            | Some(RuntimeOverlayTypeNode::Surface(_))
            | Some(RuntimeOverlayTypeNode::SurfaceSelf(_))
            | None => 0,
        },
        RuntimeTypeRef::Base { pool, node } => match registry.get_pool(pool).and_then(|loaded| loaded.bundle.types.get(node.0 as usize)) {
            Some(entry) => match &entry.form {
                TypeNode::Nominal { .. } => base_constructor_arity(registry, pool, node),
                TypeNode::Applied { origin, arguments } => base_constructor_arity(registry, pool, *origin).saturating_sub(arguments.len()),
                _ => 0,
            },
            None => 0,
        },
    }
}

pub fn display(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, handle: RuntimeTypeRef) -> String {
    display_inner(context, registry, heap, handle, 0)
}

/// Renders a static value argument; compound values show only their shape.
fn display_value(
    registry: &RuntimeTypingRegistry,
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::static_value::StaticValueNodeId,
) -> String {
    use telos_type_meta::static_value::StaticValueNode;
    let Some(entry) = registry.get_pool(pool).and_then(|loaded| loaded.bundle.static_values.get(node.0 as usize)) else {
        return "<unresolved-value>".to_string();
    };
    match &entry.node {
        StaticValueNode::Unit => "()".to_string(),
        StaticValueNode::Bool(value) => value.to_string(),
        StaticValueNode::Char(value) => format!("{value:?}"),
        StaticValueNode::Int(value) => value.to_string(),
        StaticValueNode::FloatBits(bits) => f64::from_bits(*bits).to_string(),
        StaticValueNode::String(value) => format!("{value:?}"),
        StaticValueNode::Symbol(value) => format!("#{value}"),
        StaticValueNode::SelectorPattern(encoded) => format!("#{encoded}"),
        StaticValueNode::Range(range) => {
            let fmt_bound = |bound: &telos_type_meta::range_value::StaticRangeBound| match bound {
                telos_type_meta::range_value::StaticRangeBound::Int(i) => i.to_string(),
                telos_type_meta::range_value::StaticRangeBound::FloatBits(bits) => f64::from_bits(*bits).to_string(),
            };
            let lower = range.lower().map(fmt_bound).unwrap_or_default();
            let upper = range.upper().map(fmt_bound).unwrap_or_default();
            let op = if range.upper_inclusive() { "..=" } else { ".." };
            format!("{lower}{op}{upper}")
        }
        _ => "<value>".to_string(),
    }
}

fn display_inner(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, handle: RuntimeTypeRef, depth: usize) -> String {
    if depth >= MAX_DISPLAY_DEPTH {
        return "…".to_string();
    }
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id) {
            Some(RuntimeOverlayTypeNode::Nominal { class }) => heap.class(*class).name.clone(),
            Some(RuntimeOverlayTypeNode::ExactCase { variant, enum_type }) => {
                format!("{}::{}", display_inner(context, registry, heap, *enum_type, depth + 1), variant.selector)
            }
            Some(RuntimeOverlayTypeNode::Applied { origin, arguments }) => {
                let args = arguments
                    .iter()
                    .map(|arg| match arg {
                        RuntimeStaticArgument::Term(ty) => display_inner(context, registry, heap, *ty, depth + 1),
                        RuntimeStaticArgument::RecordRow(row) => format!(
                            "{{{}{}}}",
                            row.fields
                                .iter()
                                .map(|field| format!("{}: {}", field.key, display_inner(context, registry, heap, field.ty, depth + 1)))
                                .collect::<Vec<_>>()
                                .join(", "),
                            row.tail.as_ref().map_or(String::new(), |tail| format!(
                                "{}**R{}",
                                if row.fields.is_empty() { "" } else { ", " },
                                tail.index
                            ))
                        ),
                        RuntimeStaticArgument::DynamicType => "Dynamic".to_string(),
                        RuntimeStaticArgument::ValueParameter(parameter) => format!("<value-parameter:{}>", parameter.index),
                        RuntimeStaticArgument::Value { pool, node } => display_value(registry, *pool, *node),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{}<{}>", display_inner(context, registry, heap, *origin, depth + 1), args)
            }
            Some(RuntimeOverlayTypeNode::Union(members)) => members
                .iter()
                .map(|member| display_inner(context, registry, heap, *member, depth + 1))
                .collect::<Vec<_>>()
                .join(" | "),
            Some(RuntimeOverlayTypeNode::Intersection(members)) => members
                .iter()
                .map(|member| display_inner(context, registry, heap, *member, depth + 1))
                .collect::<Vec<_>>()
                .join(" & "),
            Some(RuntimeOverlayTypeNode::Tuple(elements)) => format!(
                "({})",
                elements
                    .iter()
                    .map(|element| {
                        let ty = display_inner(context, registry, heap, element.ty, depth + 1);
                        element.label.as_ref().map_or_else(|| ty.clone(), |label| format!("{label}: {ty}"))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Some(RuntimeOverlayTypeNode::OpenTuple {
                elements,
                positional_remainder,
                labeled_remainder,
            }) => {
                let mut parts = elements
                    .iter()
                    .map(|element| {
                        let ty = display_inner(context, registry, heap, element.ty, depth + 1);
                        element.label.as_ref().map_or(ty.clone(), |label| format!("{label}: {ty}"))
                    })
                    .collect::<Vec<_>>();
                match positional_remainder {
                    crate::typing::overlay::RuntimePackRemainder::None => {}
                    crate::typing::overlay::RuntimePackRemainder::Unconstrained => parts.push("...".to_string()),
                    crate::typing::overlay::RuntimePackRemainder::Typed(ty) => {
                        parts.push(format!("*: {}", display_inner(context, registry, heap, *ty, depth + 1)));
                    }
                }
                match labeled_remainder {
                    crate::typing::overlay::RuntimePackRemainder::None => {}
                    crate::typing::overlay::RuntimePackRemainder::Unconstrained => parts.push("**...".to_string()),
                    crate::typing::overlay::RuntimePackRemainder::Typed(ty) => {
                        parts.push(format!("**: {}", display_inner(context, registry, heap, *ty, depth + 1)));
                    }
                }
                format!("({})", parts.join(", "))
            }
            Some(RuntimeOverlayTypeNode::TypePack(elements)) => format!(
                "*({})",
                elements
                    .iter()
                    .map(|element| display_inner(context, registry, heap, *element, depth + 1))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Some(RuntimeOverlayTypeNode::LabeledTypePack(elements)) => format!(
                "**({})",
                elements
                    .iter()
                    .map(|element| format!("{}: {}", element.label, display_inner(context, registry, heap, element.element, depth + 1)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Some(RuntimeOverlayTypeNode::CompleteTypePack { positionals, labeled }) => format!(
                "***({}, {})",
                display_inner(context, registry, heap, *positionals, depth + 1),
                display_inner(context, registry, heap, *labeled, depth + 1)
            ),
            Some(RuntimeOverlayTypeNode::Pack(elements)) => format!(
                "Pack<{}>",
                elements
                    .iter()
                    .map(|element| {
                        let ty = display_inner(context, registry, heap, element.ty, depth + 1);
                        element.label.as_ref().map_or(ty.clone(), |label| format!("{label}: {ty}"))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Some(RuntimeOverlayTypeNode::OpenPack {
                elements,
                positional_remainder,
                labeled_remainder,
            }) => {
                let mut parts = elements
                    .iter()
                    .map(|element| {
                        let ty = display_inner(context, registry, heap, element.ty, depth + 1);
                        element.label.as_ref().map_or(ty.clone(), |label| format!("{label}: {ty}"))
                    })
                    .collect::<Vec<_>>();
                match positional_remainder {
                    crate::typing::overlay::RuntimePackRemainder::None => {}
                    crate::typing::overlay::RuntimePackRemainder::Unconstrained => parts.push("*...".to_string()),
                    crate::typing::overlay::RuntimePackRemainder::Typed(ty) => {
                        parts.push(format!("*: {}", display_inner(context, registry, heap, *ty, depth + 1)));
                    }
                }
                match labeled_remainder {
                    crate::typing::overlay::RuntimePackRemainder::None => {}
                    crate::typing::overlay::RuntimePackRemainder::Unconstrained => parts.push("**...".to_string()),
                    crate::typing::overlay::RuntimePackRemainder::Typed(ty) => {
                        parts.push(format!("**: {}", display_inner(context, registry, heap, *ty, depth + 1)));
                    }
                }
                format!("Pack<{}>", parts.join(", "))
            }
            Some(RuntimeOverlayTypeNode::Record(fields)) => format!(
                "{{{}}}",
                fields
                    .iter()
                    .map(|f| format!("{}: {}", f.key, display_inner(context, registry, heap, f.ty, depth + 1)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Some(RuntimeOverlayTypeNode::AnonymousRecord { fields, remainder }) => {
                let mut parts: Vec<_> = fields
                    .iter()
                    .map(|f| format!("{}: {}", f.key, display_inner(context, registry, heap, f.ty, depth + 1)))
                    .collect();
                match remainder {
                    crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: None } => parts.push("**".to_string()),
                    crate::typing::overlay::RuntimeRecordRemainder::Unconstrained { key_type: Some(k) } => {
                        parts.push(format!("**{} => Any", display_inner(context, registry, heap, *k, depth + 1)));
                    }
                    crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type: None, value_type } => {
                        parts.push(format!("**{}", display_inner(context, registry, heap, *value_type, depth + 1)));
                    }
                    crate::typing::overlay::RuntimeRecordRemainder::Typed { key_type: Some(k), value_type } => {
                        parts.push(format!(
                            "**{} => {}",
                            display_inner(context, registry, heap, *k, depth + 1),
                            display_inner(context, registry, heap, *value_type, depth + 1)
                        ));
                    }
                }
                format!("{{{}}}", parts.join(", "))
            }
            Some(RuntimeOverlayTypeNode::Callable { parameters, return_type }) => format!(
                "({}) -> {}",
                parameters
                    .iter()
                    .map(|parameter| display_inner(context, registry, heap, parameter.ty, depth + 1))
                    .collect::<Vec<_>>()
                    .join(", "),
                display_inner(context, registry, heap, *return_type, depth + 1)
            ),
            Some(RuntimeOverlayTypeNode::TypeLambda { parameters, body }) => {
                let params = parameters.iter().map(|p| p.name.as_ref()).collect::<Vec<_>>().join(", ");
                format!("<{}> =>> {}", params, display_inner(context, registry, heap, *body, depth + 1))
            }
            Some(RuntimeOverlayTypeNode::Special(name)) => name.to_string(),
            Some(RuntimeOverlayTypeNode::SelfType(_)) => "Self".to_string(),
            Some(RuntimeOverlayTypeNode::CallKey(key)) => format!("CallKey<{}, ...>", display_inner(context, registry, heap, key.surface, depth + 1)),
            Some(RuntimeOverlayTypeNode::SurfaceOf(inner)) => format!("{}::Surface", display_inner(context, registry, heap, *inner, depth + 1)),
            Some(RuntimeOverlayTypeNode::Surface(_)) => "protocol { ... }".to_string(),
            Some(RuntimeOverlayTypeNode::SurfaceSelf(idx)) => format!("Self#{idx}"),
            None => "<invalid-type>".to_string(),
        },
        RuntimeTypeRef::Base { pool, node } => match registry.get_pool(pool).and_then(|pool| pool.bundle.types.get(node.0 as usize)) {
            Some(entry) => match &entry.form {
                TypeNode::Never => "Never".to_string(),
                TypeNode::Any => "Any".to_string(),
                TypeNode::TypeForm(_) => "TypeForm".to_string(),
                TypeNode::BoundType(level) => format!("BoundType({level})"),
                TypeNode::Unit => "()".to_string(),
                TypeNode::ConstInt(value) => value.to_string(),
                TypeNode::Exact(value) => format!("exact({})", display_value(registry, pool, *value)),
                TypeNode::StaticData(data) => format!("StaticData::{}", data.constructor.case_name),
                TypeNode::Nominal { declaration } => declaration.path.last().map_or_else(|| "<nominal>".to_string(), |name| name.to_string()),
                TypeNode::Applied { origin, arguments } => {
                    let origin = RuntimeTypeRef::Base { pool, node: *origin };
                    let args = arguments
                        .iter()
                        .map(|arg| match arg {
                            telos_type_meta::type_node::StaticArgumentRef::Term(arg) => {
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *arg }, depth + 1)
                            }
                            telos_type_meta::type_node::StaticArgumentRef::RecordRow(row) => {
                                let fields = row
                                    .fields
                                    .iter()
                                    .map(|field| {
                                        format!(
                                            "{}: {}",
                                            field.key,
                                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1)
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                let tail = row
                                    .tail
                                    .as_ref()
                                    .map_or(String::new(), |tail| format!("{}**R{}", if fields.is_empty() { "" } else { ", " }, tail.index));
                                format!("{{{fields}{tail}}}")
                            }
                            telos_type_meta::type_node::StaticArgumentRef::GeneralRecordRow(_) => "<unpublished-row>".to_string(),
                            telos_type_meta::type_node::StaticArgumentRef::DynamicType => "Dynamic".to_string(),
                            telos_type_meta::type_node::StaticArgumentRef::Value(value) => display_value(registry, pool, *value),
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{}<{}>", display_inner(context, registry, heap, origin, depth + 1), args)
                }
                TypeNode::StaticApplication(application) => {
                    let name = application.definition.path.last().map_or("<static-type-function>", |name| name.as_ref());
                    let args = application
                        .arguments
                        .iter()
                        .map(|&argument| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: argument }, depth + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("{name}<{args}>")
                }
                TypeNode::Surface(_) | TypeNode::RecursiveSurface(_) => "protocol { ... }".to_string(),
                TypeNode::SurfaceSelf(idx) => format!("Self#{idx}"),
                TypeNode::ExactCase { variant, enum_type } => format!(
                    "{}::{}",
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *enum_type }, depth + 1),
                    variant.selector
                ),
                TypeNode::Union(members) => members
                    .iter()
                    .map(|member| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *member }, depth + 1))
                    .collect::<Vec<_>>()
                    .join(" | "),
                TypeNode::Intersection(members) => members
                    .iter()
                    .map(|member| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *member }, depth + 1))
                    .collect::<Vec<_>>()
                    .join(" & "),
                TypeNode::Tuple(elements) => format!(
                    "({})",
                    elements
                        .iter()
                        .map(|element| {
                            let ty = display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: element.ty }, depth + 1);
                            element.label.as_ref().map_or_else(|| ty.clone(), |label| format!("{label}: {ty}"))
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                TypeNode::OpenTuple(open_tuple) => {
                    let mut parts = open_tuple
                        .elements
                        .iter()
                        .map(|element| {
                            let mut s = String::new();
                            if let Some(label) = &element.label {
                                s.push_str(label);
                                s.push_str(": ");
                            }
                            s.push_str(&display_inner(
                                context,
                                registry,
                                heap,
                                RuntimeTypeRef::Base { pool, node: element.ty },
                                depth + 1,
                            ));
                            if matches!(element.presence, telos_type_meta::type_node::StructuralMemberPresenceRef::Optional) {
                                s.push('?');
                            }
                            s
                        })
                        .collect::<Vec<_>>();
                    match &open_tuple.positional_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => {}
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => {
                            parts.push("...".to_string());
                        }
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(ty) => {
                            parts.push(format!(
                                "...{}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *ty }, depth + 1)
                            ));
                        }
                    }
                    match &open_tuple.labeled_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => {}
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => {
                            parts.push("**...".to_string());
                        }
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(ty) => {
                            parts.push(format!(
                                "**...{}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *ty }, depth + 1)
                            ));
                        }
                    }
                    format!("({})", parts.join(", "))
                }
                TypeNode::Record(fields) => format!(
                    "{{{}}}",
                    fields
                        .iter()
                        .map(|field| format!(
                            "{}: {}",
                            field.key,
                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1)
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                // The metadata validator rejects query-only nodes in runtime
                // bundles; never render one as a supported runtime type.
                TypeNode::GeneralRecord(_) => "<unpublished-record>".to_string(),
                TypeNode::AnonymousRecord(anon_rec) => {
                    let mut parts = anon_rec
                        .fields
                        .iter()
                        .map(|field| {
                            let opt = if matches!(field.presence, telos_type_meta::type_node::StructuralMemberPresenceRef::Optional) {
                                "?"
                            } else {
                                ""
                            };
                            format!(
                                "{}{}: {}",
                                field.key,
                                opt,
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1)
                            )
                        })
                        .collect::<Vec<_>>();
                    match &anon_rec.remainder {
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Unconstrained => {
                            parts.push("**...".to_string());
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::Typed(ty) => {
                            parts.push(format!(
                                "**...{}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *ty }, depth + 1)
                            ));
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedUnconstrained { key_type } => {
                            parts.push(format!(
                                "**[{}]: ...",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *key_type }, depth + 1)
                            ));
                        }
                        telos_type_meta::type_node::AnonymousRecordRemainderRef::KeyedTyped { key_type, value_type } => {
                            parts.push(format!(
                                "**[{}]: {}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *key_type }, depth + 1),
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *value_type }, depth + 1)
                            ));
                        }
                    }
                    format!("{{{}}}", parts.join(", "))
                }
                TypeNode::OpenRecord(open_rec) => format!(
                    "{{{}, **R{}}}",
                    open_rec
                        .fields
                        .iter()
                        .map(|field| format!(
                            "{}: {}",
                            field.key,
                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: field.ty }, depth + 1)
                        ))
                        .collect::<Vec<_>>()
                        .join(", "),
                    open_rec.tail.index
                ),
                TypeNode::Callable(callable) => format!(
                    "({}) -> {}",
                    callable
                        .parameters
                        .iter()
                        .map(|param| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: param.ty }, depth + 1))
                        .collect::<Vec<_>>()
                        .join(", "),
                    display_inner(
                        context,
                        registry,
                        heap,
                        RuntimeTypeRef::Base {
                            pool,
                            node: callable.return_type
                        },
                        depth + 1
                    )
                ),
                TypeNode::Parameter(parameter) => format!("T{}", parameter.index),
                TypeNode::SelfType(_) => "Self".to_string(),
                TypeNode::TypeLambda(_) => "<type-lambda>".to_string(),
                TypeNode::Existential { trait_application, associated } => {
                    let name = trait_application.declaration.path.last().map_or("<trait>", |name| name.as_ref());
                    let mut arguments = Vec::new();
                    for &node in &trait_application.arguments {
                        arguments.push(display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node }, depth + 1));
                    }
                    for binding in associated {
                        let ty = display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: binding.ty }, depth + 1);
                        arguments.push(format!("#{} = {ty}", binding.requirement.index));
                    }
                    if arguments.is_empty() {
                        format!("any {name}")
                    } else {
                        format!("any {name}<{}>", arguments.join(", "))
                    }
                }
                TypeNode::AssociatedProjection {
                    subject,
                    trait_application,
                    requirement,
                } => {
                    let subject_str = display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *subject }, depth + 1);
                    let trait_name = trait_application.declaration.path.last().map_or_else(|| "<trait>", |name| name.as_ref());
                    format!("<{} as {}>::#{}", subject_str, trait_name, requirement.index)
                }
                TypeNode::TypePack(elements) => format!(
                    "TypePack({})",
                    elements
                        .iter()
                        .map(|elem| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *elem }, depth + 1))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                TypeNode::LabeledTypePack(elements) => format!(
                    "LabeledTypePack({})",
                    elements
                        .iter()
                        .map(|elem| format!(
                            "{}: {}",
                            elem.label,
                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: elem.element }, depth + 1)
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                TypeNode::OpenTypePack { fixed, remainder } => {
                    use telos_type_meta::type_node::AnonymousTupleRemainderRef as R;
                    let mut parts = fixed
                        .iter()
                        .map(|&node| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node }, depth + 1))
                        .collect::<Vec<_>>();
                    match remainder {
                        R::None => {}
                        R::Unconstrained => parts.push("*:".into()),
                        R::Typed(node) => parts.push(format!(
                            "*: {}",
                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *node }, depth + 1)
                        )),
                    }
                    format!("TypePack({})", parts.join(", "))
                }
                TypeNode::OpenLabeledTypePack { fixed, remainder } => {
                    use telos_type_meta::type_node::AnonymousTupleRemainderRef as R;
                    let mut parts = fixed
                        .iter()
                        .map(|element| {
                            format!(
                                "{}: {}",
                                element.label,
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: element.element }, depth + 1)
                            )
                        })
                        .collect::<Vec<_>>();
                    match remainder {
                        R::None => {}
                        R::Unconstrained => parts.push("**:".into()),
                        R::Typed(node) => parts.push(format!(
                            "**: {}",
                            display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *node }, depth + 1)
                        )),
                    }
                    format!("LabeledTypePack({})", parts.join(", "))
                }
                TypeNode::CompleteTypePack { positionals, labeled } => format!(
                    "CompleteTypePack({}, {})",
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *positionals }, depth + 1),
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *labeled }, depth + 1)
                ),
                TypeNode::TypePackConcat(segments) => format!(
                    "TypePackConcat({})",
                    segments
                        .iter()
                        .map(|segment| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *segment }, depth + 1))
                        .collect::<Vec<_>>()
                        .join(" ++ ")
                ),
                TypeNode::LabeledTypePackConcat(segments) => format!(
                    "LabeledTypePackConcat({})",
                    segments
                        .iter()
                        .map(|segment| display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *segment }, depth + 1))
                        .collect::<Vec<_>>()
                        .join(" ++ ")
                ),
                TypeNode::TupleFromPacks { positionals, labeled } => format!(
                    "TupleFromPacks({}, {})",
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *positionals }, depth + 1),
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *labeled }, depth + 1)
                ),
                TypeNode::CallableFromPacks {
                    positionals,
                    labeled,
                    return_type,
                } => format!(
                    "CallableFromPacks({}, {}, {})",
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *positionals }, depth + 1),
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *labeled }, depth + 1),
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *return_type }, depth + 1)
                ),
                TypeNode::TypeMemberProjection(proj) => {
                    let subject_str = display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: proj.subject }, depth + 1);
                    format!(
                        "{}::{}",
                        subject_str,
                        match &proj.selector {
                            telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) => name.as_ref(),
                            telos_type_meta::type_node::TypeMemberSelectorRef::Subscript => "[]",
                            telos_type_meta::type_node::TypeMemberSelectorRef::Any => "_",
                        }
                    )
                }
                TypeNode::Pack(pack) => {
                    let mut parts = pack
                        .elements
                        .iter()
                        .map(|element| {
                            let mut s = String::new();
                            if let Some(label) = &element.label {
                                s.push_str(label);
                                s.push_str(": ");
                            }
                            s.push_str(&display_inner(
                                context,
                                registry,
                                heap,
                                RuntimeTypeRef::Base { pool, node: element.ty },
                                depth + 1,
                            ));
                            if matches!(element.presence, telos_type_meta::type_node::StructuralMemberPresenceRef::Optional) {
                                s.push('?');
                            }
                            s
                        })
                        .collect::<Vec<_>>();
                    match &pack.positional_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => {}
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => {
                            parts.push("*...".to_string());
                        }
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(ty) => {
                            parts.push(format!(
                                "*: {}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *ty }, depth + 1)
                            ));
                        }
                    }
                    match &pack.labeled_remainder {
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::None => {}
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Unconstrained => {
                            parts.push("**...".to_string());
                        }
                        telos_type_meta::type_node::AnonymousTupleRemainderRef::Typed(ty) => {
                            parts.push(format!(
                                "**: {}",
                                display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *ty }, depth + 1)
                            ));
                        }
                    }
                    format!("Pack<{}>", parts.join(", "))
                }
                TypeNode::PackFromPacks { positionals, labeled } => format!(
                    "PackFromPacks({}, {})",
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *positionals }, depth + 1),
                    display_inner(context, registry, heap, RuntimeTypeRef::Base { pool, node: *labeled }, depth + 1)
                ),
            },
            None => "<invalid-type>".to_string(),
        },
    }
}

pub fn equivalent(context: &TypingContextData, registry: &RuntimeTypingRegistry, left: RuntimeTypeRef, right: RuntimeTypeRef) -> bool {
    crate::typing::identity::equivalent(context, registry, left, right)
}

pub fn nominal_class(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<ClassId> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Nominal { class } => Some(*class),
            _ => None,
        },
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            if let TypeNode::Nominal { declaration } = &entry.form {
                registry.resolve_nominal(declaration)
            } else {
                None
            }
        }
    }
}

/// Resolves the nominal class object represented by a closed nominal or
/// applied runtime type. Applied types contribute their nominal origin while
/// retaining the full type identity in the type environment.
pub fn nominal_origin_class(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<ClassId> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Nominal { class } => Some(*class),
            RuntimeOverlayTypeNode::Applied { origin, .. } => nominal_class(context, registry, *origin),
            RuntimeOverlayTypeNode::ExactCase { enum_type, .. } => nominal_origin_class(context, registry, *enum_type),
            _ => None,
        },
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            match &entry.form {
                TypeNode::Nominal { declaration } => registry.resolve_nominal(declaration),
                TypeNode::Applied { origin, .. } => nominal_class(context, registry, RuntimeTypeRef::Base { pool, node: *origin }),
                TypeNode::ExactCase { enum_type, .. } => nominal_origin_class(context, registry, RuntimeTypeRef::Base { pool, node: *enum_type }),
                _ => None,
            }
        }
    }
}

/// Finite required routable selector scope of a grounded structural surface.
///
/// This is the runtime counterpart of proxy-creation selector projection in
/// semantic lowering. It deliberately ignores optional entries and the open
/// tail: neither grants generated proxy authority. Rest patterns remain
/// encoded patterns so proxy stub synthesis can match them by selector family.
pub(crate) fn structural_surface_proxy_scope(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<Box<[Box<str>]>> {
    let mut selectors = match handle {
        RuntimeTypeRef::Overlay(id) => {
            let RuntimeOverlayTypeNode::Surface(row) = context.overlay.type_node(id)? else {
                return None;
            };
            row.entries
                .iter()
                .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
                .map(|entry| entry.selector.clone())
                .chain(
                    row.rest_entries
                        .iter()
                        .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
                        .map(|entry| entry.domain.encode().into_boxed_str()),
                )
                .collect::<Vec<_>>()
        }
        RuntimeTypeRef::Base { pool, node } => {
            let entry = registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?;
            let row = match &entry.form {
                TypeNode::Surface(row) | TypeNode::RecursiveSurface(row) => row,
                _ => return None,
            };
            row.entries
                .iter()
                .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
                .map(|entry| entry.selector.clone())
                .chain(
                    row.rest_entries
                        .iter()
                        .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
                        .map(|entry| entry.pattern.clone()),
                )
                .collect::<Vec<_>>()
        }
    };
    selectors.sort();
    selectors.dedup();
    Some(selectors.into_boxed_slice())
}

/// Resolves the nominal class object represented by a closed nominal, applied,
/// or behavioral-surface (`T::Surface`) runtime type.
pub fn surface_origin_class(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeTypeRef) -> Option<ClassId> {
    match handle {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::SurfaceOf(inner) => surface_origin_class(context, registry, *inner),
            _ => nominal_origin_class(context, registry, handle),
        },
        RuntimeTypeRef::Base { pool, node } => {
            // A closed `X::Surface` published in a pool stays a member
            // projection; runtime instantiation only rewrites it to
            // `SurfaceOf` when it rebuilds the node.
            if let Some(entry) = registry.get_pool(pool).and_then(|loaded| loaded.bundle.types.get(node.0 as usize))
                && let TypeNode::TypeMemberProjection(projection) = &entry.form
                && projection.arguments.is_empty()
                && matches!(&projection.selector, telos_type_meta::type_node::TypeMemberSelectorRef::Named(name) if &**name == "Surface")
            {
                return surface_origin_class(
                    context,
                    registry,
                    RuntimeTypeRef::Base {
                        pool,
                        node: projection.subject,
                    },
                );
            }
            nominal_origin_class(context, registry, handle)
        }
    }
}

pub fn subtype(context: &TypingContextData, registry: &RuntimeTypingRegistry, heap: &Heap, left: RuntimeTypeRef, right: RuntimeTypeRef) -> bool {
    if equivalent(context, registry, left, right) {
        return true;
    }
    if let RuntimeTypeRef::Overlay(right_id) = right
        && let Some(RuntimeOverlayTypeNode::SurfaceOf(right_inner)) = context.overlay.type_node(right_id)
    {
        let right_inner = *right_inner;
        if let RuntimeTypeRef::Overlay(left_id) = left
            && let Some(RuntimeOverlayTypeNode::SurfaceOf(left_inner)) = context.overlay.type_node(left_id)
        {
            return subtype(context, registry, heap, *left_inner, right_inner);
        }
        return subtype(context, registry, heap, left, right_inner);
    }
    if let (Some(left_class), Some(right_class)) = (nominal_class(context, registry, left), nominal_class(context, registry, right)) {
        let mut current = heap.class(left_class).superclass;
        while let Some(sup) = current {
            if sup == right_class {
                return true;
            }
            current = heap.class(sup).superclass;
        }
    }
    false
}

pub fn nominal_overlay(context: &mut TypingContextData, class: ClassId) -> RuntimeTypeRef {
    context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal { class })
}

pub fn overlay_id(handle: RuntimeTypeRef) -> Option<RuntimeOverlayTypeId> {
    match handle {
        RuntimeTypeRef::Overlay(id) => Some(id),
        RuntimeTypeRef::Base { .. } => None,
    }
}

pub fn kind_children(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeKindRef) -> Option<Vec<RuntimeKindRef>> {
    match handle {
        RuntimeKindRef::Overlay(id) => match context.overlay.kind_node(id)? {
            RuntimeOverlayKindNode::Type => Some(Vec::new()),
            RuntimeOverlayKindNode::Arrow { parameters, .. } => Some(parameters.to_vec()),
        },
        RuntimeKindRef::Base { pool, node } => match &registry.get_pool(pool)?.bundle.kinds.get(node.0 as usize)?.node {
            telos_type_meta::kind::KindNode::Type
            | telos_type_meta::kind::KindNode::RecordRow
            | telos_type_meta::kind::KindNode::TypePack
            | telos_type_meta::kind::KindNode::LabeledTypePack
            | telos_type_meta::kind::KindNode::CompleteTypePack
            | telos_type_meta::kind::KindNode::Row { .. }
            | telos_type_meta::kind::KindNode::Bound { .. }
            | telos_type_meta::kind::KindNode::PackRepr { .. }
            | telos_type_meta::kind::KindNode::StaticDomain(_) => Some(Vec::new()),
            telos_type_meta::kind::KindNode::Arrow { parameters, .. } => Some(
                parameters
                    .iter()
                    .filter_map(|parameter| base_type_as_kind(registry, pool, parameter.element))
                    .collect(),
            ),
            telos_type_meta::kind::KindNode::LegacyArrow { parameters, .. } => {
                Some(parameters.iter().map(|node| RuntimeKindRef::Base { pool, node: *node }).collect())
            }
        },
    }
}

/// Reads a base type node as a kind when it is `TypeForm<k>`.
fn base_type_as_kind(
    registry: &RuntimeTypingRegistry,
    pool: crate::typing::handle::MetadataPoolId,
    node: telos_type_meta::type_node::TypeNodeId,
) -> Option<RuntimeKindRef> {
    match &registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form {
        TypeNode::TypeForm(kind) => Some(RuntimeKindRef::Base { pool, node: *kind }),
        _ => None,
    }
}

pub fn kind_result(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeKindRef) -> Option<RuntimeKindRef> {
    match handle {
        RuntimeKindRef::Overlay(id) => match context.overlay.kind_node(id)? {
            RuntimeOverlayKindNode::Type => None,
            RuntimeOverlayKindNode::Arrow { result, .. } => Some(**result),
        },
        RuntimeKindRef::Base { pool, node } => match &registry.get_pool(pool)?.bundle.kinds.get(node.0 as usize)?.node {
            telos_type_meta::kind::KindNode::Type
            | telos_type_meta::kind::KindNode::RecordRow
            | telos_type_meta::kind::KindNode::TypePack
            | telos_type_meta::kind::KindNode::LabeledTypePack
            | telos_type_meta::kind::KindNode::CompleteTypePack
            | telos_type_meta::kind::KindNode::Row { .. }
            | telos_type_meta::kind::KindNode::Bound { .. }
            | telos_type_meta::kind::KindNode::PackRepr { .. }
            | telos_type_meta::kind::KindNode::StaticDomain(_) => None,
            telos_type_meta::kind::KindNode::Arrow { result, .. } => base_type_as_kind(registry, pool, *result),
            telos_type_meta::kind::KindNode::LegacyArrow { result, .. } => Some(RuntimeKindRef::Base { pool, node: *result }),
        },
    }
}

pub fn kind_display(context: &TypingContextData, registry: &RuntimeTypingRegistry, handle: RuntimeKindRef) -> String {
    match handle {
        RuntimeKindRef::Overlay(id) => match context.overlay.kind_node(id) {
            Some(RuntimeOverlayKindNode::Type) => "Type".to_string(),
            Some(RuntimeOverlayKindNode::Arrow { parameters, result }) => {
                let parameters = parameters
                    .iter()
                    .map(|kind| kind_display(context, registry, *kind))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{} -> {}", parameters, kind_display(context, registry, **result))
            }
            None => "<invalid-kind>".to_string(),
        },
        RuntimeKindRef::Base { pool, node } => match registry.get_pool(pool).and_then(|pool| pool.bundle.kinds.get(node.0 as usize)) {
            Some(entry) => match &entry.node {
                telos_type_meta::kind::KindNode::Type => "Type".to_string(),
                telos_type_meta::kind::KindNode::RecordRow => "RecordFields".to_string(),
                telos_type_meta::kind::KindNode::TypePack => "TypePack".to_string(),
                telos_type_meta::kind::KindNode::LabeledTypePack => "LabeledTypePack".to_string(),
                telos_type_meta::kind::KindNode::CompleteTypePack => "CompleteTypePack".to_string(),
                telos_type_meta::kind::KindNode::Row { .. } => "Row".to_string(),
                telos_type_meta::kind::KindNode::Bound { level } => format!("Bound({level})"),
                telos_type_meta::kind::KindNode::PackRepr { .. } => "PackRepr".to_string(),
                telos_type_meta::kind::KindNode::StaticDomain(_) => "StaticDomain".to_string(),
                telos_type_meta::kind::KindNode::Arrow { parameters, result } => {
                    let parameters = parameters
                        .iter()
                        .map(|parameter| {
                            base_type_as_kind(registry, pool, parameter.element)
                                .map_or_else(|| "<type>".to_string(), |kind| kind_display(context, registry, kind))
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    let result = base_type_as_kind(registry, pool, *result).map_or_else(|| "<type>".to_string(), |kind| kind_display(context, registry, kind));
                    format!("{parameters} -> {result}")
                }
                telos_type_meta::kind::KindNode::LegacyArrow { parameters, result } => {
                    let parameters = parameters
                        .iter()
                        .map(|node| kind_display(context, registry, RuntimeKindRef::Base { pool, node: *node }))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "{} -> {}",
                        parameters,
                        kind_display(context, registry, RuntimeKindRef::Base { pool, node: *result })
                    )
                }
            },
            None => "<invalid-kind>".to_string(),
        },
    }
}

pub fn kind_equivalent(_context: &TypingContextData, registry: &RuntimeTypingRegistry, left: RuntimeKindRef, right: RuntimeKindRef) -> bool {
    match (left, right) {
        (RuntimeKindRef::Overlay(left), RuntimeKindRef::Overlay(right)) => left == right,
        (
            RuntimeKindRef::Base {
                pool: left_pool,
                node: left_node,
            },
            RuntimeKindRef::Base {
                pool: right_pool,
                node: right_node,
            },
        ) => {
            let Some(left_pool) = registry.get_pool(left_pool) else { return false };
            let Some(right_pool) = registry.get_pool(right_pool) else { return false };
            left_pool.bundle.kinds.get(left_node.0 as usize).map(|entry| entry.structural_fingerprint)
                == right_pool.bundle.kinds.get(right_node.0 as usize).map(|entry| entry.structural_fingerprint)
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// TypeParameter inspection
// ---------------------------------------------------------------------------

pub fn type_param_record(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeTypeParameterRef,
) -> Option<&telos_type_meta::generic::TypeParameterRecord> {
    registry
        .get_pool(handle.pool)
        .and_then(|loaded| loaded.bundle.parameters.get(handle.index as usize))
}

pub fn type_param_name(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeParameterRef) -> Option<String> {
    type_param_record(registry, handle).map(|r| r.name.to_string())
}

pub fn type_param_kind(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeParameterRef) -> Option<RuntimeKindRef> {
    type_param_record(registry, handle).map(|r| RuntimeKindRef::Base {
        pool: handle.pool,
        node: r.kind,
    })
}

pub fn type_param_variance(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeParameterRef) -> Option<Option<&'static str>> {
    let rec = type_param_record(registry, handle)?;
    match rec.id.owner {
        telos_type_meta::generic::StableTypeParameterOwnerRef::Declaration(_) => {
            let v = match rec.variance {
                telos_type_meta::generic::VarianceRef::Covariant => "covariant",
                telos_type_meta::generic::VarianceRef::Contravariant => "contravariant",
                telos_type_meta::generic::VarianceRef::Invariant => "invariant",
            };
            Some(Some(v))
        }
        telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(_) => Some(None),
        telos_type_meta::generic::StableTypeParameterOwnerRef::Impl(_) => Some(None),
    }
}

pub fn type_param_constraints(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeTypeParameterRef,
) -> Vec<crate::typing::handle::RuntimeGenericConstraintRef> {
    let Some(loaded) = registry.get_pool(handle.pool) else { return Vec::new() };
    let Some(param_record) = loaded.bundle.parameters.get(handle.index as usize) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    for (sig_idx, sig) in loaded.bundle.generic_signatures.iter().enumerate() {
        if sig.owner == param_record.id.owner {
            for (c_idx, _c) in sig.constraints.iter().enumerate() {
                results.push(crate::typing::handle::RuntimeGenericConstraintRef {
                    pool: handle.pool,
                    signature: telos_type_meta::generic::GenericSignatureRecordId(sig_idx as u32),
                    index: c_idx as u32,
                });
            }
        }
    }
    results
}

// ---------------------------------------------------------------------------
// GenericSignature inspection
// ---------------------------------------------------------------------------

pub fn generic_sig_record(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericSignatureRef,
) -> Option<&telos_type_meta::generic::GenericSignatureRecord> {
    registry
        .get_pool(handle.pool)
        .and_then(|loaded| loaded.bundle.generic_signatures.get(handle.id.0 as usize))
}

pub fn generic_sig_parameters(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericSignatureRef,
) -> Vec<crate::typing::handle::RuntimeTypeParameterRef> {
    let Some(loaded) = registry.get_pool(handle.pool) else { return Vec::new() };
    let Some(sig) = loaded.bundle.generic_signatures.get(handle.id.0 as usize) else {
        return Vec::new();
    };
    sig.parameters
        .iter()
        .filter_map(|p_ref| {
            loaded
                .bundle
                .parameters
                .iter()
                .position(|rec| rec.id == *p_ref)
                .map(|idx| crate::typing::handle::RuntimeTypeParameterRef {
                    pool: handle.pool,
                    index: idx as u32,
                })
        })
        .collect()
}

pub fn generic_sig_constraints(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericSignatureRef,
) -> Vec<crate::typing::handle::RuntimeGenericConstraintRef> {
    let Some(sig) = generic_sig_record(registry, handle) else { return Vec::new() };
    (0..sig.constraints.len())
        .map(|idx| crate::typing::handle::RuntimeGenericConstraintRef {
            pool: handle.pool,
            signature: handle.id,
            index: idx as u32,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// GenericConstraint inspection
// ---------------------------------------------------------------------------

pub fn generic_constraint_ref(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericConstraintRef,
) -> Option<&telos_type_meta::generic::GenericConstraintRef> {
    let sig = generic_sig_record(
        registry,
        crate::typing::handle::RuntimeGenericSignatureRef {
            pool: handle.pool,
            id: handle.signature,
        },
    )?;
    sig.constraints.get(handle.index as usize)
}

pub fn generic_constraint_relation(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeGenericConstraintRef) -> Option<&'static str> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Subtype { .. } => Some("subtype"),
        telos_type_meta::generic::GenericConstraintRef::Equivalent { .. } => Some("equivalent"),
        telos_type_meta::generic::GenericConstraintRef::Conforms { .. } => Some("conforms"),
    }
}

pub fn generic_constraint_subject(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeGenericConstraintRef) -> Option<RuntimeTypeRef> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Conforms { subject, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *subject,
        }),
        _ => None,
    }
}

pub fn generic_constraint_trait_declaration(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericConstraintRef,
) -> Option<&telos_type_meta::identity::StableDeclarationRef> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Conforms { trait_application, .. } => Some(&trait_application.declaration),
        _ => None,
    }
}

pub fn generic_constraint_trait_arguments(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeGenericConstraintRef,
) -> Option<Vec<RuntimeTypeRef>> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Conforms { trait_application, .. } => Some(
            trait_application
                .arguments
                .iter()
                .map(|node| RuntimeTypeRef::Base {
                    pool: handle.pool,
                    node: *node,
                })
                .collect(),
        ),
        _ => None,
    }
}

pub fn generic_constraint_left(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeGenericConstraintRef) -> Option<RuntimeTypeRef> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Subtype { lower, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *lower,
        }),
        telos_type_meta::generic::GenericConstraintRef::Equivalent { left, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *left,
        }),
        telos_type_meta::generic::GenericConstraintRef::Conforms { subject, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *subject,
        }),
    }
}

pub fn generic_constraint_right(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeGenericConstraintRef) -> Option<RuntimeTypeRef> {
    match generic_constraint_ref(registry, handle)? {
        telos_type_meta::generic::GenericConstraintRef::Subtype { upper, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *upper,
        }),
        telos_type_meta::generic::GenericConstraintRef::Equivalent { right, .. } => Some(RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *right,
        }),
        telos_type_meta::generic::GenericConstraintRef::Conforms { .. } => None,
    }
}

// ---------------------------------------------------------------------------
// CallableSignature inspection
// ---------------------------------------------------------------------------

pub fn callable_record(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
) -> Option<&telos_type_meta::declaration::CallableSemanticRecord> {
    registry
        .get_pool(handle.pool)
        .and_then(|loaded| loaded.bundle.callables.get(handle.record.0 as usize))
}

pub fn callable_generic_signature(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
) -> Option<crate::typing::handle::RuntimeGenericSignatureRef> {
    let rec = callable_record(registry, handle)?;
    rec.generic_signature
        .map(|id| crate::typing::handle::RuntimeGenericSignatureRef { pool: handle.pool, id })
}

pub fn callable_parameters(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
) -> Vec<crate::typing::handle::RuntimeCallableParameterRef> {
    let Some(rec) = callable_record(registry, handle) else { return Vec::new() };
    (0..rec.parameters.len())
        .map(|idx| crate::typing::handle::RuntimeCallableParameterRef {
            callable: handle,
            index: idx as u32,
        })
        .collect()
}

pub fn specialize_type(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    raw_type: RuntimeTypeRef,
    receiver: Option<RuntimeTypeRef>,
) -> RuntimeTypeRef {
    let Some(receiver) = receiver else { return raw_type };
    match raw_type {
        RuntimeTypeRef::Base { pool, node } => {
            if let Some(loaded) = registry.get_pool(pool) {
                if let Some(entry) = loaded.bundle.types.get(node.0 as usize) {
                    if let TypeNode::Parameter(param) = &entry.form {
                        if let Some(receiver_args) = static_arguments(context, registry, receiver) {
                            if let Some(RuntimeStaticArgument::Term(arg)) = receiver_args.get(param.index as usize) {
                                return *arg;
                            }
                        } else if let Some(arg) = arguments(context, registry, receiver).and_then(|args| args.get(param.index as usize).copied()) {
                            return arg;
                        }
                    }
                }
            }
            raw_type
        }
        RuntimeTypeRef::Overlay(_) => raw_type,
    }
}

pub fn callable_parameter_type_at(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
    index: usize,
) -> Option<RuntimeTypeRef> {
    let rec = callable_record(registry, handle)?;
    let param = rec.parameters.get(index)?;
    let raw = match &param.ty {
        telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } => RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *form,
        },
        _ => return None,
    };
    Some(specialize_type(context, registry, raw, handle.specialization_receiver))
}

pub fn callable_return_type(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableSignatureRef,
) -> Option<RuntimeTypeRef> {
    let rec = callable_record(registry, handle)?;
    let raw = match &rec.return_type {
        telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } => RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *form,
        },
        _ => return None,
    };
    Some(specialize_type(context, registry, raw, handle.specialization_receiver))
}

// ---------------------------------------------------------------------------
// CallableParameter inspection
// ---------------------------------------------------------------------------

pub fn callable_param_record(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableParameterRef,
) -> Option<&telos_type_meta::declaration::CallableParameterRecord> {
    let callable = callable_record(registry, handle.callable)?;
    callable.parameters.get(handle.index as usize)
}

pub fn callable_param_local_name(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeCallableParameterRef) -> Option<String> {
    callable_param_record(registry, handle).map(|p| p.local_name.to_string())
}

pub fn callable_param_external_label(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeCallableParameterRef) -> Option<Option<String>> {
    callable_param_record(registry, handle).map(|p| p.external_label.as_ref().map(|s| s.to_string()))
}

pub fn callable_param_rest_mode(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeCallableParameterRef) -> &'static str {
    match callable_param_record(registry, handle).map(|p| p.rest) {
        Some(telos_type_meta::declaration::RestModeRef::None) => "none",
        Some(telos_type_meta::declaration::RestModeRef::Anonymous) => "anonymous",
        Some(telos_type_meta::declaration::RestModeRef::Named) => "named",
        Some(telos_type_meta::declaration::RestModeRef::Positional) => "positional",
        Some(telos_type_meta::declaration::RestModeRef::Labeled) => "labeled",
        Some(telos_type_meta::declaration::RestModeRef::Complete) => "complete",
        None => "none",
    }
}

pub fn callable_param_type(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeCallableParameterRef,
) -> Option<RuntimeTypeRef> {
    callable_parameter_type_at(context, registry, handle.callable, handle.index as usize)
}

// ---------------------------------------------------------------------------
// FieldSignature inspection
// ---------------------------------------------------------------------------

pub fn field_record(
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeFieldSignatureRef,
) -> Option<&telos_type_meta::declaration::FieldSemanticRecord> {
    registry
        .get_pool(handle.pool)
        .and_then(|loaded| loaded.bundle.fields.get(handle.record.0 as usize))
}

pub fn field_name(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeFieldSignatureRef) -> Option<String> {
    field_record(registry, handle).map(|f| f.field.name.to_string())
}

pub fn field_mutable(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeFieldSignatureRef) -> bool {
    field_record(registry, handle).is_some_and(|f| matches!(f.mutability, telos_type_meta::declaration::FieldMutabilityRef::Mutable))
}

pub fn field_type(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    handle: crate::typing::handle::RuntimeFieldSignatureRef,
) -> Option<RuntimeTypeRef> {
    let rec = field_record(registry, handle)?;
    let raw = match &rec.ty {
        telos_type_meta::declaration::PublishedTypeSlot::Known { form, .. } => RuntimeTypeRef::Base {
            pool: handle.pool,
            node: *form,
        },
        _ => return None,
    };
    Some(specialize_type(context, registry, raw, handle.specialization_receiver))
}

// ---------------------------------------------------------------------------
// TypeUse inspection
// ---------------------------------------------------------------------------

pub fn type_use_record(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeUseRef) -> Option<&telos_type_meta::bundle::TypeUseRecord> {
    registry
        .get_pool(handle.pool)
        .and_then(|loaded| loaded.bundle.occurrences.get(handle.index as usize))
}

pub fn type_use_denotation(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeUseRef) -> Option<RuntimeTypeRef> {
    let rec = type_use_record(registry, handle)?;
    match rec.status {
        telos_type_meta::bundle::TypeUseStatusRef::Known(node) => Some(RuntimeTypeRef::Base { pool: handle.pool, node }),
        _ => None,
    }
}

pub fn type_use_written(registry: &RuntimeTypingRegistry, handle: crate::typing::handle::RuntimeTypeUseRef) -> Option<String> {
    type_use_record(registry, handle).and_then(|rec| rec.written.as_ref().map(|s| s.to_string()))
}

// ---------------------------------------------------------------------------
// Declaration queries
// ---------------------------------------------------------------------------

pub fn declaration_record_for_class(
    registry: &RuntimeTypingRegistry,
    class_id: ClassId,
) -> Option<(crate::typing::handle::MetadataPoolId, &telos_type_meta::declaration::DeclarationTypeRecord)> {
    let declaration = registry.declaration_for_nominal(class_id)?;
    for (pool_idx, loaded) in registry.pools().iter().enumerate() {
        for decl in loaded.bundle.declarations.iter() {
            if decl.declaration == *declaration {
                return Some((crate::typing::handle::MetadataPoolId(pool_idx as u32), decl));
            }
        }
    }
    None
}

pub fn generic_signature_of_declaration(
    registry: &RuntimeTypingRegistry,
    class_id: ClassId,
    _heap: &Heap,
) -> Option<crate::typing::handle::RuntimeGenericSignatureRef> {
    let (pool, decl) = declaration_record_for_class(registry, class_id)?;
    decl.generic_signature.map(|id| crate::typing::handle::RuntimeGenericSignatureRef { pool, id })
}

pub fn declared_supertype_of_declaration(registry: &RuntimeTypingRegistry, class_id: ClassId, _heap: &Heap) -> Option<RuntimeTypeRef> {
    let (pool, decl) = declaration_record_for_class(registry, class_id)?;
    decl.superclass_template.map(|node| RuntimeTypeRef::Base { pool, node })
}

// ---------------------------------------------------------------------------
// Member lookup
// ---------------------------------------------------------------------------

pub fn lookup_member(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    receiver: RuntimeTypeRef,
    selector: &str,
    is_class_side: bool,
) -> Option<crate::typing::handle::RuntimeCallableSignatureRef> {
    let (nominal_class, specialization_receiver) = match receiver {
        RuntimeTypeRef::Overlay(id) => match context.overlay.type_node(id)? {
            RuntimeOverlayTypeNode::Nominal { class } => (*class, None),
            RuntimeOverlayTypeNode::Applied { origin, .. } => {
                let origin_class = match origin {
                    RuntimeTypeRef::Overlay(origin_id) => match context.overlay.type_node(*origin_id)? {
                        RuntimeOverlayTypeNode::Nominal { class } => *class,
                        _ => return None,
                    },
                    RuntimeTypeRef::Base { pool, node } => {
                        let loaded = registry.get_pool(*pool)?;
                        let entry = loaded.bundle.types.get(node.0 as usize)?;
                        if let TypeNode::Nominal { declaration } = &entry.form {
                            registry.resolve_nominal(declaration)?
                        } else {
                            return None;
                        }
                    }
                };
                (origin_class, Some(receiver))
            }
            _ => return None,
        },
        RuntimeTypeRef::Base { pool, node } => {
            let loaded = registry.get_pool(pool)?;
            let entry = loaded.bundle.types.get(node.0 as usize)?;
            match &entry.form {
                TypeNode::Nominal { declaration } => (registry.resolve_nominal(declaration)?, None),
                TypeNode::Applied { origin, .. } => {
                    let origin_entry = loaded.bundle.types.get(origin.0 as usize)?;
                    if let TypeNode::Nominal { declaration } = &origin_entry.form {
                        (registry.resolve_nominal(declaration)?, Some(receiver))
                    } else {
                        return None;
                    }
                }
                _ => return None,
            }
        }
    };

    let (pool, decl) = declaration_record_for_class(registry, nominal_class)?;
    let callables = if is_class_side { &decl.class_callables } else { &decl.instance_callables };

    let loaded = registry.get_pool(pool)?;
    for (rec_idx, callable_rec) in loaded.bundle.callables.iter().enumerate() {
        if callables.contains(&callable_rec.callable) && callable_rec.callable.selector.as_ref() == selector {
            return Some(crate::typing::handle::RuntimeCallableSignatureRef {
                pool,
                record: telos_type_meta::declaration::CallableRecordId(rec_idx as u32),
                specialization_receiver,
            });
        }
    }

    None
}
