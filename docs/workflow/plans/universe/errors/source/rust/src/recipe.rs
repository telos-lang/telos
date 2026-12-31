//! Bind one resolved Universe error attribute to logical components. Both
//! interpolation and selector syntax come from telos-ast. The caller supplies
//! canonical lookup, conformance and format evidence from one semantic world.
use crate::{TypeId, Witness};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};
use telos_ast::ast::{AttrKind, Attribute, BinaryOp, Expr, PackItem, PackLabel, SourceRange as Span, SymbolLiteralKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Component(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Site {
    Product,
    Case(u64),
}

#[derive(Debug, Clone, Copy)]
pub enum Evidence {
    Missing,
    Direct { proof: Witness, existential: bool },
    Optional { inner: Witness },
}

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub id: Component,
    pub ty: TypeId,
    pub error: Evidence,
}

/// Obtained from resolved attribute and static value queries, never a
/// comparison with the local name of an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Recipe,
    Forward,
    Other,
}

pub trait Semantics {
    fn route(&self, attr: &Attribute) -> Route;
    fn field(&self, name: &str) -> Option<Field>;
    /// Includes defaulted and non-public components.
    fn fields(&self) -> &[Field];
    fn formatter(&self, field: Field, spec: Option<&str>) -> Option<Witness>;
    fn code_constant(&self, expr: &Expr) -> Option<String> {
        if let Expr::String { value, .. } = expr { Some(value.clone()) } else { None }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub at: Span,
    pub reason: &'static str,
    pub related: Option<Span>,
}
fn problem(at: Span, reason: &'static str) -> Problem {
    Problem { at, reason, related: None }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Text(String),
    Hole {
        field: Component,
        format: Witness,
        spec: Option<String>,
        at: Span,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template(pub Vec<Part>);

impl Template {
    /// Lowering substitutes selected field getters and formatter witnesses.
    /// No expression is evaluated while the recipe is being checked.
    pub fn emit<W: fmt::Write + ?Sized>(&self, out: &mut W, mut project: impl FnMut(&mut W, Component, Witness, Option<&str>) -> fmt::Result) -> fmt::Result {
        for part in &self.0 {
            match part {
                Part::Text(text) => out.write_str(text)?,
                Part::Hole { field, format, spec, .. } => project(out, *field, *format, spec.as_deref())?,
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DisplayPlan {
    User,
    Forward,
    Generated(Template),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cause {
    pub field: Component,
    pub proof: Witness,
    pub optional: bool,
    pub at: Option<Span>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub site: Site,
    pub at: Span,
    pub display: DisplayPlan,
    pub code: Option<String>,
    pub help: Option<Template>,
    pub cause: Option<Cause>,
    pub convert_from: Option<TypeId>,
}

impl Plan {
    /// For rename, go-to-definition and invalidation. No reflected field lookup.
    pub fn references(&self) -> impl Iterator<Item = (Component, Span)> + '_ {
        let text = match &self.display {
            DisplayPlan::Generated(t) => Some(t),
            _ => None,
        };
        let selected = self.cause.and_then(|c| c.at.map(|at| (c.field, at)));
        text.into_iter()
            .chain(self.help.as_ref())
            .flat_map(|t| &t.0)
            .filter_map(|part| match part {
                Part::Hole { field, at, .. } => Some((*field, *at)),
                _ => None,
            })
            .chain(selected)
    }
}

fn template(input: &Expr, cause: Option<Cause>, env: &impl Semantics) -> Result<Template, Problem> {
    let mut work = vec![input];
    let mut parts = Vec::new();
    let mut nonempty = false;
    while let Some(e) = work.pop() {
        match e {
            // A source '+' has an operator range. Only the implicit joins
            // introduced by interpolate_string are allowed here.
            Expr::Binary(b) if matches!(b.op, BinaryOp::Add) && b.op_range.is_none() => {
                work.push(&b.right);
                work.push(&b.left);
            }
            Expr::String { value, range } => {
                if value.chars().any(char::is_control) {
                    return Err(problem(*range, "use a single line without control characters"));
                }
                nonempty |= !value.trim().is_empty();
                if !value.is_empty() {
                    parts.push(Part::Text(value.clone()));
                }
            }
            Expr::GetProperty(g) if g.interpolation_site.is_some() => {
                let Expr::Var { value, range } = &g.object else {
                    return Err(problem(g.object.range(), "use one local component name"));
                };
                let field = env.field(value).ok_or_else(|| problem(*range, "unknown component"))?;
                if cause.is_some_and(|c| c.field == field.id) {
                    return Err(problem(*range, "the cause is already rendered separately"));
                }
                let spec = g.format_spec.as_deref();
                if spec.is_some_and(|s| s.ends_with('?')) {
                    return Err(problem(*range, "Debug is unavailable in public error templates"));
                }
                let format = env.formatter(field, spec).ok_or_else(|| problem(*range, "missing format evidence"))?;
                parts.push(Part::Hole {
                    field: field.id,
                    format,
                    spec: spec.map(str::to_owned),
                    at: *range,
                });
                nonempty = true;
            }
            _ => return Err(problem(e.range(), "expected a literal or interpolated template")),
        }
    }
    if !nonempty {
        return Err(problem(input.range(), "empty error template"));
    }
    Ok(Template(parts))
}

pub fn valid_code(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_uppercase) && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// This stage is invoked only for immutable products and exact sum cases.
/// The resolver checks selector conflicts, access, termination and coherence
/// of generic implementations before admitting their canonical evidence.
pub fn bind(source: &str, owner: TypeId, site: Site, attrs: &[Attribute], manual_display: bool, env: &impl Semantics) -> Result<Option<Plan>, Problem> {
    let mut applicable = attrs.iter().filter_map(|a| {
        let route = env.route(a);
        (route != Route::Other).then_some((a, route))
    });
    let Some((a, route)) = applicable.next() else { return Ok(None) };
    if let Some((b, _)) = applicable.next() {
        return Err(Problem {
            at: b.range,
            reason: "repeated error recipe",
            related: Some(a.range),
        });
    }
    let at = a.range;
    let forward = route == Route::Forward;
    let has_call = match &a.kind {
        AttrKind::UserMember { call, .. } => *call,
        AttrKind::User(_) => source
            .get(at.start..at.end)
            .ok_or_else(|| problem(at, "unavailable attribute source"))?
            .ends_with(')'),
        _ => return Err(problem(at, "unexpected builtin attribute")),
    };
    if a.arguments.is_empty() && has_call {
        return Err(problem(at, "remove empty parentheses or supply a message"));
    }
    let mut text = None;
    let mut help_expr = None;
    let mut code = None;
    let mut explicit = None;
    let mut convert = false;
    let mut labels = BTreeSet::new();
    for (n, arg) in a.arguments.iter().enumerate() {
        let PackItem::Labeled {
            label: PackLabel::Static { text: label, .. },
            value,
            ..
        } = arg
        else {
            if let PackItem::Positional { expr, .. } = arg
                && n == 0
                && !forward
            {
                text = Some(expr);
                continue;
            }
            return Err(problem(arg.range(), "expected one leading template and static labels"));
        };
        if !labels.insert(label.as_str()) {
            return Err(problem(arg.range(), "duplicate error label"));
        }
        if forward && label != "convert" {
            return Err(problem(arg.range(), "forwarding cannot override metadata"));
        }
        match label.as_str() {
            "code" => {
                code = Some(
                    env.code_constant(value)
                        .filter(|v| valid_code(v))
                        .ok_or_else(|| problem(value.range(), "expected a constant uppercase diagnostic code"))?,
                );
            }
            "help" => help_expr = Some(value),
            "convert" => match value {
                Expr::Boolean { value: true, .. } => convert = true,
                _ => return Err(problem(value.range(), "use convert: true or omit it")),
            },
            "cause" => {
                let name = match value {
                    Expr::Symbol(s) => match &s.kind {
                        SymbolLiteralKind::Name(n) => Some(n),
                        _ => None,
                    },
                    _ => None,
                }
                .ok_or_else(|| problem(value.range(), "expected a component symbol"))?;
                explicit = Some((
                    env.field(name).ok_or_else(|| problem(value.range(), "unknown cause component"))?,
                    Some(value.range()),
                ));
            }
            _ => return Err(problem(arg.range(), "unknown error label")),
        }
    }
    let selected = if forward || convert {
        if explicit.is_some() {
            return Err(problem(at, "conversion already selects the cause"));
        }
        let [single] = env.fields() else {
            return Err(problem(at, "requires exactly one component"));
        };
        Some((*single, None))
    } else {
        explicit
    };
    let cause = match selected {
        Some((field, span)) => {
            let (proof, optional) = match field.error {
                Evidence::Direct { proof, existential } if !convert || (!existential && field.ty != owner) => (proof, false),
                Evidence::Optional { inner } if !convert && !forward => (inner, true),
                _ => return Err(problem(span.unwrap_or(at), "invalid error evidence or conversion source")),
            };
            Some(Cause {
                field: field.id,
                proof,
                optional,
                at: span,
            })
        }
        None => None,
    };
    // A generated getter and a stored component cannot both own the
    // same selector. User-defined getter result types are checked by the
    // conformance query, including when no recipe supplies a default.
    for (name, generated) in [
        ("message", forward || text.is_some()),
        ("diagnosticCode", forward || code.is_some()),
        ("help", forward || help_expr.is_some()),
        ("cause", cause.is_some()),
    ] {
        if generated && env.field(name).is_some() {
            return Err(problem(at, "a component already owns the generated getter"));
        }
    }
    let display = match (forward, text, manual_display, site) {
        (true, None, false, _) => DisplayPlan::Forward,
        (false, Some(e), false, _) => DisplayPlan::Generated(template(e, cause, env)?),
        (false, None, true, Site::Product) if !convert => DisplayPlan::User,
        _ => return Err(problem(at, "provide exactly one Display owner and a template for each non-forwarding case")),
    };
    Ok(Some(Plan {
        site,
        at,
        display,
        code,
        cause,
        help: help_expr.map(|e| template(e, cause, env)).transpose()?,
        convert_from: selected.filter(|_| convert).map(|(field, _)| field.ty),
    }))
}

/// One index per package revision. Rechecking an owner replaces its entire
/// contribution atomically. Dropping the last recipe removes its old entries.
#[derive(Clone, Debug, Default)]
pub struct Package {
    entries: BTreeMap<TypeId, Vec<Plan>>,
}
impl Package {
    pub fn get(&self, owner: TypeId) -> Option<&[Plan]> {
        self.entries.get(&owner).map(Vec::as_slice)
    }
    pub fn publish(&mut self, owner: TypeId, declaration: Span, expected: &BTreeSet<Site>, plans: Vec<Plan>) -> Result<(), Problem> {
        if plans.is_empty() {
            self.entries.remove(&owner);
            return Ok(());
        }
        let actual = plans.iter().map(|p| p.site).collect::<BTreeSet<_>>();
        if actual != *expected || actual.len() != plans.len() || (actual.contains(&Site::Product) && actual.len() != 1) {
            return Err(problem(declaration, "missing, duplicate or misplaced error recipe"));
        }
        let mut codes = BTreeMap::new();
        for (_, other) in self.entries.iter().filter(|(id, _)| **id != owner) {
            for p in other {
                if let Some(c) = &p.code {
                    codes.insert(c, p.at);
                }
            }
        }
        let mut conversions = BTreeMap::new();
        for p in &plans {
            if let Some(c) = &p.code
                && let Some(first) = codes.insert(c, p.at)
            {
                return Err(Problem {
                    at: p.at,
                    reason: "duplicate package diagnostic code",
                    related: Some(first),
                });
            }
            if let Some(s) = p.convert_from
                && let Some(first) = conversions.insert(s, p.at)
            {
                return Err(Problem {
                    at: p.at,
                    reason: "overlapping error conversions",
                    related: Some(first),
                });
            }
        }
        self.entries.insert(owner, plans);
        Ok(())
    }
}
