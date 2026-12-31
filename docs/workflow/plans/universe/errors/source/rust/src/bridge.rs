//! Execution adapters for checked sends and declaration recipes.
//! Host rendering is deliberately separate from live witness dispatch.
use crate::{
    MAX_BYTES, Witness,
    control::{Exit, Origin, Payload, Raised, Stop},
    flow::{Operation, Proof, Send},
    recipe::{Cause, Component, DisplayPlan, Part, Plan, Template},
    render::{Code, Fault, Id, Node},
};
use std::{
    convert::Infallible,
    fmt::{self, Write},
    sync::Arc,
};
use telos_ast::ast::SourceRange;

/// Values are rooted by the caller. A dynamic rejection is an already
/// constructed guest TypeError with TypeCheckSite::Boundary. A host failure
/// during its allocation stays in the outer channel.
pub enum Checked<H> {
    Admitted(Witness),
    Rejected(Payload<H>),
}
pub trait Dispatch<H> {
    fn check_dynamic(&mut self, receiver: &H) -> Result<Checked<H>, Stop>;
    fn origin(&self, site: SourceRange) -> Origin;
    /// Execute the exposed route with its normal proxy and visibility rules.
    /// A transformed or intercepting route may transfer control itself.
    /// Only the terminal Error.raise native returns its payload to this adapter.
    fn enter_raise(&mut self, via: Send, receiver: Payload<H>) -> Exit<Payload<H>, H>;
}

pub fn raise<H>(vm: &mut impl Dispatch<H>, op: Operation, receiver: H) -> Exit<Infallible, H> {
    let Operation::Raise { evidence, via, site } = op else {
        return Exit::Host(Stop::Fatal);
    };
    let origin = vm.origin(site);
    let proof = match evidence {
        Proof::Static(w) => w,
        Proof::Missing => return Exit::Host(Stop::Fatal),
        Proof::CheckDynamic => match vm.check_dynamic(&receiver) {
            Err(stop) => return Exit::Host(stop),
            Ok(Checked::Rejected(typed)) => return Exit::Raise(Raised::new(typed, origin, None, None, None)),
            Ok(Checked::Admitted(w)) => w,
        },
    };
    vm.enter_raise(
        via,
        Payload {
            handle: receiver,
            evidence: proof,
        },
    )
    .then(|value| Exit::Raise(Raised::new(value, origin, None, None, None)))
}

struct Output {
    text: String,
    cut: bool,
}
impl Write for Output {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.cut {
            return Ok(());
        }
        let left = MAX_BYTES - self.text.len();
        if s.len() <= left {
            self.text.push_str(s);
            return Ok(());
        }
        let mut end = left;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        self.text.push_str(&s[..end]);
        self.cut = true;
        Ok(())
    }
}

/// For an explicit call only. Project fields by ID, preserving witness,
/// cause lifting and any formatter failure. No parsing or lookup by spelling.
pub trait LiveValue {
    fn write_field(&self, id: Component, formatter: Witness, spec: Option<&str>, out: &mut dyn Write) -> Result<(), Fault>;
    fn display(&self, out: &mut dyn Write) -> Result<(), Fault>;
    fn cause(&self, selected: Cause) -> Result<Option<Id>, Fault>;
}

fn evaluate(t: Option<&Template>, value: &impl LiveValue) -> Result<Arc<str>, Fault> {
    let mut out = Output {
        text: String::new(),
        cut: false,
    };
    if let Some(template) = t {
        for part in &template.0 {
            if out.cut {
                break;
            }
            match part {
                Part::Text(text) => out.write_str(text).map_err(|_| Fault::GuestFormatter)?,
                Part::Hole { field, format, spec, .. } => value.write_field(*field, *format, spec.as_deref(), &mut out)?,
            }
        }
    } else {
        value.display(&mut out)?;
    }
    if out.cut {
        while out.text.len() + 3 > MAX_BYTES {
            out.text.pop();
        }
        out.text.push('…');
    }
    Ok(out.text.into())
}

pub fn live_node(package: u64, plan: &Plan, value: &impl LiveValue) -> Result<Node, Fault> {
    let cause = match plan.cause {
        None => None,
        Some(selected) => {
            let next = value.cause(selected)?;
            if next.is_none() && !selected.optional {
                return Err(Fault::Host(Stop::Fatal));
            }
            next
        }
    };
    let summary = match &plan.display {
        DisplayPlan::Forward => return Ok(Node::forward(cause.ok_or(Fault::Host(Stop::Fatal))?)),
        DisplayPlan::Generated(t) => evaluate(Some(t), value)?,
        DisplayPlan::User => evaluate(None, value)?,
    };
    Ok(Node {
        summary: Some(summary),
        cause,
        code: plan.code.as_deref().map(|c| Code { package, value: c.into() }),
        help: plan.help.as_ref().map(|t| evaluate(Some(t), value)).transpose()?,
        ..Node::default()
    })
}

/// Only compiler-approved scalar projections are representable here. No
/// guest formatter, dynamic conversion, user getter or Debug path exists.
#[derive(Debug)]
pub enum SafeScalar<'a> {
    Count(usize),
    Signed(i64),
    Flag(bool),
    PublicText(&'a str),
}
pub struct SafeValue<'a> {
    pub name: &'a str,
    pub fields: &'a std::collections::BTreeMap<Component, SafeScalar<'a>>,
    /// Already verified by the read-only layout adapter.
    pub cause: Option<Id>,
}
fn safe_template(t: &Template, v: &SafeValue<'_>) -> Option<Arc<str>> {
    let mut out = Output {
        text: String::new(),
        cut: false,
    };
    t.emit(&mut out, |w, field, _, spec| {
        let scalar = v.fields.get(&field).ok_or(fmt::Error)?;
        match (scalar, spec) {
            (SafeScalar::Count(n), None) => write!(w, "{n}"),
            (SafeScalar::Signed(n), None) => write!(w, "{n}"),
            (SafeScalar::Flag(b), None) => write!(w, "{b}"),
            (SafeScalar::PublicText(s), None) => w.write_str(s),
            // Nontrivial format specifications require an approved formatter.
            // Never run a user implementation during unwind.
            _ => Err(fmt::Error),
        }
    })
    .ok()?;
    if out.cut {
        return None;
    }
    Some(out.text.into())
}
pub fn frozen_node(package: u64, plan: &Plan, value: &SafeValue<'_>) -> Node {
    if plan.display == DisplayPlan::Forward
        && let Some(cause) = value.cause
    {
        return Node::forward(cause);
    }
    let summary = match &plan.display {
        DisplayPlan::Generated(t) => safe_template(t, value),
        _ => None,
    }
    .unwrap_or_else(|| value.name.into());
    Node {
        summary: Some(summary),
        code: plan.code.as_deref().map(|c| Code { package, value: c.into() }),
        help: plan.help.as_ref().and_then(|t| safe_template(t, value)),
        cause: plan.cause.and(value.cause),
        ..Node::default()
    }
}
