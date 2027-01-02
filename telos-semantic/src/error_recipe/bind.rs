use super::*;
use crate::console_intrinsic::{FormatSpec, FormatType};
use crate::core_surface::universe_declaration;
use crate::identity::DispatchSide;
use crate::static_constant::StaticConstantId;
use crate::static_value::StaticValueData;
use crate::types::{GenericConstraint, GenericSignature, TypeTerm, id::TypeId, store::TypeData};
use telos_ast::ast::{AttrKind, BinaryOp, Expr, PackItem, PackLabel, SymbolLiteralKind};
use telos_common::selector::{Selector, SelectorSlot};
use telos_native_meta::UniverseKey;

type Checked<T> = Result<T, Box<SemanticDiagnostic>>;

struct Field<'a> {
    id: Component,
    name: &'a str,
    ty: Option<TypeId>,
}

struct Context<'a> {
    snapshot: &'a SemanticSnapshot,
    owner: &'a DeclarationId,
    fields: Vec<Field<'a>>,
    generics: Option<&'a GenericSignature>,
}

pub(super) fn owner(snapshot: &SemanticSnapshot, owner: &DeclarationId, draft: &Draft) -> Checked<Vec<Site>> {
    let mut sites = Vec::new();
    for (variant, attr) in &draft.attributes {
        let missing = || Box::new(invalid(&owner.module, attr.range, "missing checked data layout for this recipe"));
        let (fields, generics) = if let Some(id) = variant {
            let root = snapshot.enum_semantics.enum_info(owner).ok_or_else(missing)?;
            if root.variants.len() != draft.attributes.len() || !root.variants.contains(id) {
                return Err(missing());
            }
            let case = snapshot.enum_semantics.variant_info(id).ok_or_else(missing)?;
            (
                case.fields
                    .iter()
                    .map(|c| Field {
                        id: Component::Case(c.id.clone()),
                        name: &c.local_name,
                        ty: c.declared_type.canonical_type(),
                    })
                    .collect(),
                root.generic_signature.as_ref(),
            )
        } else {
            let data = snapshot.data_semantics.data_info(owner).ok_or_else(missing)?;
            (
                data.components
                    .iter()
                    .map(|c| Field {
                        id: Component::Product(c.id.clone()),
                        name: &c.local_name,
                        ty: c.declared_type.canonical_type(),
                    })
                    .collect(),
                data.generic_signature.as_ref(),
            )
        };
        let ctx = Context {
            snapshot,
            owner,
            fields,
            generics,
        };
        sites.push(ctx.site(attr, variant.clone())?);
    }
    let manual = sites[0].message.is_empty() && !sites[0].forward;
    let mut display = false;
    for (_, c) in snapshot
        .conformance_index
        .iter()
        .filter(|(_, c)| c.target == ConformanceTarget::Declaration(owner.clone()))
    {
        if c.trait_ref.declaration == formatter("Display") && manual {
            display = true;
        } else if c.trait_ref.declaration == formatter("Display") || c.trait_ref == registered_error_trait() {
            return Err(Box::new(
                invalid(&owner.module, sites[0].range, "recipe conflicts with an explicit conformance").with_label_in(
                    c.source.module.clone(),
                    c.source.range,
                    "explicit implementation",
                ),
            ));
        }
    }
    if manual && !display {
        return Err(Box::new(invalid(
            &owner.module,
            draft.definition.name_range,
            "implement Display for this product or supply an error message",
        )));
    }
    let owns = |name: &str| match name {
        "message" => !manual,
        "cause" => sites.iter().any(|s| s.cause.is_some()),
        "diagnosticCode" => sites.iter().any(|s| s.code.is_some() || s.forward),
        "help" => sites.iter().any(|s| !s.help.is_empty() || s.forward),
        _ => false,
    };
    if let Some(components) = draft.definition.components() {
        for c in components {
            if owns(&c.local_name) {
                return Err(Box::new(
                    invalid(&owner.module, c.name_range, "stored component conflicts with the generated error surface")
                        .with_label(sites[0].range, "error recipe"),
                ));
            }
        }
    }
    for (id, signature) in snapshot.callable_signatures.iter_declaration_owner(owner) {
        if id.side == DispatchSide::Instance
            && let Some(source) = &signature.source
            && (owns(&id.selector.encode()) || !manual && id.selector.encode() == "format(_)")
        {
            return Err(Box::new(
                invalid(&owner.module, sites[0].range, "error recipe conflicts with a handwritten member").with_label_in(
                    source.module.clone(),
                    source.range,
                    "handwritten member",
                ),
            ));
        }
    }
    Ok(sites)
}

impl Context<'_> {
    fn error(&self, r: SourceRange, m: impl Into<String>) -> Box<SemanticDiagnostic> {
        Box::new(invalid(&self.owner.module, r, m))
    }

    fn field(&self, name: &str, range: SourceRange) -> Checked<&Field<'_>> {
        self.fields
            .iter()
            .find(|c| c.name == name && !name.starts_with('_'))
            .ok_or_else(|| self.error(range, format!("no visible component named '{name}' on this recipe owner")))
    }

    fn trait_implies(&self, root: &DeclarationId, required: &DeclarationId) -> bool {
        let mut visited = BTreeSet::new();
        let mut queue = vec![root];
        while let Some(current) = queue.pop() {
            if current == required {
                return true;
            }
            if !visited.insert(current) {
                continue;
            }
            if let Some(surface) = self.snapshot.trait_surfaces.get(current) {
                for super_ref in surface.transitive_supertraits.iter() {
                    queue.push(&super_ref.declaration);
                }
                if let Some(sig) = &surface.generic_signature {
                    for constraint in sig.constraints.iter() {
                        if let GenericConstraint::Conforms { subject, trait_ref } = constraint {
                            let is_self = match subject {
                                TypeTerm::SelfType(_) => true,
                                TypeTerm::Canonical(ty) => matches!(self.snapshot.store.get(*ty), TypeData::SelfType(_)),
                                TypeTerm::Infer(_) => false,
                            };
                            if is_self {
                                queue.push(&trait_ref.declaration);
                            }
                        }
                    }
                }
            }
        }
        false
    }

    fn bound(&self, ty: TypeId, required: &DeclarationId, range: SourceRange) -> Checked<()> {
        if matches!(self.snapshot.store.get(ty), TypeData::Parameter(_))
            && !self.generics.is_some_and(|sig| {
                sig.constraints.iter().any(|c| {
                    matches!(c, GenericConstraint::Conforms { subject: TypeTerm::Canonical(t), trait_ref }
                        if *t == ty
                            && (self.trait_implies(&trait_ref.declaration, required)
                                || (required == &formatter("Display") && trait_ref == &registered_error_trait())))
                })
            })
        {
            return Err(self.error(range, format!("missing declared {} bound for this component", required.name)));
        }
        Ok(())
    }

    fn cause(&self, expr: Option<&Expr>, convert: bool, forward: bool, range: SourceRange) -> Checked<Option<Cause>> {
        let (field, range) = if let Some(expr) = expr {
            let Expr::Symbol(symbol) = expr else {
                return Err(self.error(expr.range(), "cause must be a literal #component"));
            };
            let SymbolLiteralKind::Name(name) = &symbol.kind else {
                return Err(self.error(expr.range(), "cause requires a single #component"));
            };
            (self.field(name, expr.range())?, expr.range())
        } else if convert || forward {
            let [field] = self.fields.as_slice() else {
                return Err(self.error(range, "forwarding and conversion require exactly one payload"));
            };
            (self.field(field.name, range)?, range)
        } else {
            return Ok(None);
        };
        let mut ty = field.ty.ok_or_else(|| self.error(range, "an error cause requires a statically checked type"))?;
        let store = &self.snapshot.store;
        let option = universe_declaration(UniverseKey::Option);
        let optional = store.nominal_origin_declaration(ty) == Some(&option);
        if optional {
            if forward || convert {
                return Err(self.error(range, "a forwarding or conversion payload must be non-optional"));
            }
            let inner = store.applied_nominal_parts(ty).and_then(|(_, args)| args.first().copied());
            ty = inner.ok_or_else(|| self.error(range, "expected Option of an Error"))?;
            if store.nominal_origin_declaration(ty) == Some(&option) {
                return Err(self.error(range, "only one Option layer is allowed around a cause"));
            }
        }
        if convert && (store.nominal_origin_declaration(ty) == Some(self.owner) || matches!(store.get(ty), TypeData::Existential { .. } | TypeData::Any)) {
            return Err(self.error(range, "conversion requires a distinct, concrete or bounded error source"));
        }
        self.bound(ty, &registered_error_trait().declaration, range)?;
        // The ordinary checked existential injection in the generated getter
        // proves the concrete obligation, including other generated owners.
        Ok(Some(Cause {
            component: field.id.clone(),
            range,
            optional,
            conversion: convert,
        }))
    }

    fn template(&self, expr: &Expr, cause: Option<&Cause>, help: bool) -> Checked<Vec<Segment>> {
        let mut out = Vec::new();
        let mut todo = vec![expr];
        while let Some(part) = todo.pop() {
            match part {
                Expr::Binary(b) if matches!(b.op, BinaryOp::Add) && b.op_range.is_none() => {
                    todo.push(&b.right);
                    todo.push(&b.left);
                }
                Expr::String { value, range } => {
                    if help && value.chars().any(char::is_control) {
                        return Err(self.error(*range, "help must be one line without control characters"));
                    }
                    if !value.is_empty() {
                        out.push(Segment::Literal(value.clone()))
                    }
                }
                Expr::GetProperty(g) if g.interpolation_site.is_some() => {
                    let Expr::Var { value, range } = &g.object else {
                        return Err(self.error(g.object.range(), "a template hole must be a direct component name"));
                    };
                    let field = self.field(value, *range)?;
                    if cause.is_some_and(|c| c.component == field.id) {
                        return Err(self.error(*range, "the selected cause cannot appear in a local template"));
                    }
                    let spec_range = g.format_spec.as_ref().map(|spec| {
                        let text = &self.snapshot.sources[&self.owner.module].text;
                        let tail = text.get(range.end..g.range.end).unwrap_or_default();
                        let start = range.end + tail.find(':').map_or(0, |n| n + 1);
                        SourceRange {
                            start,
                            end: start + spec.len(),
                        }
                    });
                    let at = spec_range.unwrap_or(*range);
                    let spec =
                        FormatSpec::parse(g.format_spec.as_deref().unwrap_or("")).map_err(|e| self.error(at, format!("invalid format specification: {e}")))?;
                    if spec.fmt_type == FormatType::Debug {
                        return Err(self.error(at, "Debug is not permitted in error templates"));
                    }
                    let required = formatter(spec.fmt_type.trait_name());
                    let ty = field
                        .ty
                        .ok_or_else(|| self.error(*range, "a template component requires a statically checked type"))?;
                    self.bound(ty, &required, at)?;
                    out.push(Segment::Field {
                        component: field.id.clone(),
                        name_range: *range,
                        spec: g.format_spec.clone(),
                        spec_range,
                        formatter: required,
                    });
                }
                _ => return Err(self.error(part.range(), "expected a literal or interpolated error template")),
            }
        }
        if out.len() > telos_compiler_artifact::attribute::MAX_ERROR_TEMPLATE_SEGMENTS {
            return Err(self.error(expr.range(), "error template segment limit exceeded"));
        }
        if out.is_empty() {
            return Err(self.error(expr.range(), "empty error template"));
        }
        Ok(out)
    }

    fn code(&self, expr: &Expr) -> Checked<(String, SourceRange)> {
        let code = match expr {
            Expr::String { value, .. } => Some(value.as_str()),
            Expr::Var { value, .. } => {
                let id = self
                    .snapshot
                    .module_static_bindings
                    .get(&self.owner.module)
                    .and_then(|bindings| {
                        bindings
                            .visible_symbol_bindings()
                            .find(|(name, _)| *name == value.as_str())
                            .map(|(_, symbol)| StaticConstantId(symbol.clone()))
                    })
                    .unwrap_or_else(|| StaticConstantId::new(self.owner.module.clone(), value.as_str()));
                self.snapshot
                    .static_constants
                    .get(&id)
                    .and_then(|p| p.value)
                    .and_then(|v| self.snapshot.static_values.get(v).ok())
                    .and_then(|value| match value {
                        StaticValueData::String(id) => self.snapshot.static_values.get_string(*id),
                        _ => None,
                    })
            }
            _ => None,
        }
        .ok_or_else(|| self.error(expr.range(), "code must be a constant string"))?;
        if !valid_code(code) {
            return Err(self.error(expr.range(), "expected an uppercase ASCII error code beginning with a letter"));
        }
        Ok((code.to_owned(), expr.range()))
    }

    fn site(&self, attr: &Attribute, variant: Option<VariantId>) -> Checked<Site> {
        let forward = match &attr.kind {
            AttrKind::User(_) => false,
            AttrKind::UserMember { members, .. } if members.len() == 1 && members[0].name == "forward" => true,
            _ => return Err(self.error(attr.range, "unknown error recipe member")),
        };
        if let Some(range) = attr.argument_list_range
            && attr.arguments.is_empty()
        {
            return Err(self.error(range, "supply a message or remove the empty parentheses"));
        }
        let mut labels = BTreeMap::new();
        let mut message = None;
        let mut slots = Vec::new();
        for (i, arg) in attr.arguments.iter().enumerate() {
            match arg {
                PackItem::Positional { expr, .. } if i == 0 && !forward => {
                    message = Some(expr);
                    slots.push(SelectorSlot::Positional)
                }
                PackItem::Labeled {
                    label: PackLabel::Static { text, range },
                    value,
                    ..
                } => {
                    let label_range = SourceRange {
                        start: range.start,
                        end: range.start + text.len(),
                    };
                    if !matches!(text.as_str(), "cause" | "code" | "help" | "convert") || forward && text != "convert" {
                        return Err(self.error(label_range, format!("label '{text}' is not allowed on this recipe")));
                    }
                    if let Some(other) = labels.insert(text.as_str(), value) {
                        return Err(Box::new(
                            invalid(&self.owner.module, label_range, format!("duplicate '{text}' label")).with_label(other.range(), "first value"),
                        ));
                    }
                    slots.push(SelectorSlot::Label(text.clone()));
                }
                _ => return Err(self.error(arg.range(), "only a leading message and literal error labels are allowed")),
            }
        }
        let convert = if let Some(value) = labels.get("convert") {
            if !matches!(value, Expr::Boolean { value: true, .. }) || labels.contains_key("cause") {
                return Err(self.error(value.range(), "convert requires literal true and supplies the cause"));
            }
            true
        } else {
            false
        };
        if message.is_none() && !forward && variant.is_some() {
            return Err(self.error(attr.range, "a sum case requires a message or forward"));
        }
        let selector = if forward && slots.is_empty() {
            Selector::getter("forward")
        } else {
            Selector::method(if forward { "forward" } else { "call" }, slots)
        }
        .expect("known selector");
        let constructor = CallableId::method(attribute_id(), selector, DispatchSide::Class);
        if self.snapshot.callable_signatures.get(&constructor).is_none() {
            return Err(self.error(attr.range, format!("no declared error constructor for {}", constructor.selector.encode())));
        }
        let cause = self.cause(labels.get("cause").copied(), convert, forward, attr.range)?;
        let code = labels.get("code").map(|e| self.code(e)).transpose()?;
        let message = message.map(|e| self.template(e, cause.as_ref(), false)).transpose()?.unwrap_or_default();
        let help = labels
            .get("help")
            .map(|e| self.template(e, cause.as_ref(), true))
            .transpose()?
            .unwrap_or_default();
        Ok(Site {
            constructor,
            variant,
            range: attr.range,
            message,
            help,
            code,
            cause,
            forward,
        })
    }
}
