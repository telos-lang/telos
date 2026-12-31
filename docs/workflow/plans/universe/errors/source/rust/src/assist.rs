//! Read-only editor operations over a checked declaration snapshot. Ranges
//! are UTF-8 byte ranges. The LSP adapter maps them into its negotiated units.
use crate::{
    TypeId,
    recipe::{Component, Evidence, Field, Plan, Semantics, Site},
};
use std::collections::BTreeSet;
use telos_ast::ast::SourceRange;

#[derive(Debug, PartialEq, Eq)]
pub enum EditError {
    StaleSnapshot,
    Overlap,
}
/// The ordinary rename service validates the new identifier, checks scope
/// conflicts and provides the declaration edit. These additional ranges
/// update template and cause references of exactly that component.
pub fn rename_sites(source: &str, plan: &Plan, field: Component, old: &str) -> Result<Vec<SourceRange>, EditError> {
    let mut ranges = Vec::new();
    for (id, mut at) in plan.references() {
        if id != field {
            continue;
        }
        let text = source.get(at.start..at.end).ok_or(EditError::StaleSnapshot)?;
        if text.starts_with('#') {
            at.start += 1;
        }
        if source.get(at.start..at.end) != Some(old) {
            return Err(EditError::StaleSnapshot);
        }
        ranges.push(at);
    }
    ranges.sort_by_key(|r| std::cmp::Reverse(r.start));
    if ranges.windows(2).any(|p| p[1].end > p[0].start) {
        return Err(EditError::Overlap);
    }
    Ok(ranges)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Label {
    Code,
    Help,
    Cause,
    Convert,
}
#[derive(Default)]
pub struct Cursor {
    pub forward: bool,
    pub has_template: bool,
    pub written: BTreeSet<Label>,
    pub interpolated: BTreeSet<Component>,
}
fn permitted_cause(field: Field) -> bool {
    matches!(field.error, Evidence::Direct { .. } | Evidence::Optional { .. })
}

pub fn forward_available(env: &impl Semantics) -> bool {
    matches!(
        env.fields(),
        [Field {
            error: Evidence::Direct { .. },
            ..
        }]
    )
}

pub fn cause_choices(env: &impl Semantics, cursor: &Cursor) -> Vec<Component> {
    if cursor.forward || cursor.written.contains(&Label::Convert) {
        return vec![];
    }
    env.fields()
        .iter()
        .copied()
        .filter(|f| permitted_cause(*f) && !cursor.interpolated.contains(&f.id))
        .map(|f| f.id)
        .collect()
}

/// Only offer convert after the semantic coherence query has admitted the
/// pair. Source visibility and the destination's generic constraints apply.
pub fn remaining_labels(owner: TypeId, env: &impl Semantics, cursor: &Cursor, coherent: impl Fn(TypeId, TypeId) -> bool) -> BTreeSet<Label> {
    let mut labels = BTreeSet::new();
    if !cursor.forward {
        labels.extend([Label::Code, Label::Help]);
        if !cause_choices(env, cursor).is_empty() {
            labels.insert(Label::Cause);
        }
    }
    if (cursor.has_template || cursor.forward)
        && !cursor.written.contains(&Label::Cause)
        && let [only] = env.fields()
        && !cursor.interpolated.contains(&only.id)
        && matches!(only.error, Evidence::Direct { existential: false, .. })
        && only.ty != owner
        && coherent(only.ty, owner)
    {
        labels.insert(Label::Convert);
    }
    labels.retain(|label| !cursor.written.contains(label));
    labels
}

pub fn hole_choices(env: &impl Semantics, selected: Option<Component>, spec: Option<&str>) -> Vec<Component> {
    if spec.is_some_and(|s| s.ends_with('?')) {
        return vec![];
    }
    env.fields()
        .iter()
        .copied()
        .filter(|f| Some(f.id) != selected && env.formatter(*f, spec).is_some())
        .map(|f| f.id)
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Hover<'a> {
    pub site: Site,
    pub code: Option<&'a str>,
    pub fields: Vec<Component>,
    pub conversion: Option<TypeId>,
    pub has_help: bool,
}
pub fn hover(plan: &Plan) -> Hover<'_> {
    Hover {
        site: plan.site,
        code: plan.code.as_deref(),
        conversion: plan.convert_from,
        has_help: plan.help.is_some(),
        fields: plan.references().map(|(id, _)| id).collect::<BTreeSet<_>>().into_iter().collect(),
    }
}
