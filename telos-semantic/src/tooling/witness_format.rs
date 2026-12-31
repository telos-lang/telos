//! Centralized viewer-filtered witness formatter (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`, `MATCH-I17`).
//!
//! Formats [`CoverageWitness`] values into strict, parseable Telos pattern syntax
//! without leaking hidden nominal fields, slot-only components, or inaccessible variants.

use crate::data_semantics::DataSemanticTable;
use crate::enum_semantics::{EnumSemanticTable, VariantInfo};
use crate::field_key::FieldKey;
use crate::identity::ModuleId;
use crate::match_semantics::CoverageWitness;
use crate::surface::MemberVisibility;
use crate::types::store::TypeStore;
use telos_common::selector::SelectorBase;

/// Formats a single [`CoverageWitness`] into parseable Telos pattern syntax,
/// respecting `viewer`'s access rights over nominal variants and products.
pub fn format_coverage_witness(
    witness: &CoverageWitness,
    viewer: Option<&ModuleId>,
    store: &TypeStore,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&DataSemanticTable>,
) -> String {
    match witness {
        CoverageWitness::Wildcard => "_".to_string(),
        CoverageWitness::Bool(b) => b.to_string(),
        CoverageWitness::Char(ch) => format!("'{}'", ch.escape_default()),
        CoverageWitness::CharRange { lo, hi } => {
            if lo == hi {
                format!("'{}'", lo.escape_default())
            } else {
                format!("'{}'..='{}'", lo.escape_default(), hi.escape_default())
            }
        }
        CoverageWitness::Int(n) => n.to_bigint().to_string(),
        CoverageWitness::IntRange { lo, hi } => match (lo, hi) {
            (Some(l), Some(h)) if l == h => l.to_bigint().to_string(),
            (Some(l), Some(h)) => format!("{}..={}", l.to_bigint(), h.to_bigint()),
            (Some(l), None) => format!("{}..", l.to_bigint()),
            (None, Some(h)) => format!("..={}", h.to_bigint()),
            (None, None) => "_".to_string(),
        },
        CoverageWitness::Selector(sel) => {
            let encoded = sel.encode();
            if encoded.starts_with('#') { encoded } else { format!("#{encoded}") }
        }
        CoverageWitness::SelectorPattern(pat) => {
            let encoded = pat.encode();
            if encoded.starts_with('#') { encoded } else { format!("#{encoded}") }
        }
        CoverageWitness::Variant { variant, fields, .. } => {
            let is_same_module = viewer.is_some_and(|v| v == &variant.owner.module);
            let Some(info) = enum_table.and_then(|t| t.variant_info(variant)) else {
                return "_".to_string();
            };
            if !is_same_module && info.visibility.name != MemberVisibility::Public {
                return "_".to_string();
            }
            format_variant_with_fields(info, fields, is_same_module, viewer, store, enum_table, data_table)
        }
        CoverageWitness::Product { owner, fields, .. } => {
            let is_same_module = viewer.is_some_and(|v| v == &owner.module);
            let Some(info) = data_table.and_then(|t| t.data_info(owner)) else {
                return "_".to_string();
            };
            let mut rendered = Vec::new();
            let mut hid_any = false;
            for (idx, comp) in info.components.iter().enumerate() {
                let visible = is_same_module || !comp.local_name.starts_with('_');
                if !visible {
                    hid_any = true;
                    continue;
                }
                let child = fields
                    .iter()
                    .find(|(slot, _)| *slot == idx)
                    .map(|(_, w)| format_coverage_witness(w, viewer, store, enum_table, data_table))
                    .unwrap_or_else(|| "_".to_string());
                match &comp.external_label {
                    Some(label) => rendered.push(format!("{label}: {child}")),
                    None => rendered.push(child),
                }
            }
            if hid_any {
                rendered.push("...".to_string());
            }
            match info.shape {
                crate::data_semantics::DataShape::Record => format!("{} {{ {} }}", owner.name, rendered.join(", ")),
                crate::data_semantics::DataShape::Tuple => format!("{}({})", owner.name, rendered.join(", ")),
            }
        }
        CoverageWitness::Tuple {
            positional,
            pos_open,
            labeled,
            lab_open,
        } => {
            let mut parts: Vec<String> = positional
                .iter()
                .map(|w| format_coverage_witness(w, viewer, store, enum_table, data_table))
                .collect();
            if *pos_open {
                parts.push("*_".to_string());
            }
            for (label, w) in labeled.iter() {
                let child = format_coverage_witness(w, viewer, store, enum_table, data_table);
                parts.push(format!("{label}: {child}"));
            }
            if *lab_open {
                parts.push("**_".to_string());
            }
            if parts.is_empty() {
                "()".to_string()
            } else if parts.len() == 1 && !*pos_open && labeled.is_empty() && !*lab_open {
                format!("({},)", parts[0])
            } else {
                format!("({})", parts.join(", "))
            }
        }
        CoverageWitness::Record { fields, has_rest } => {
            let mut parts: Vec<String> = fields
                .iter()
                .map(|(k, w)| {
                    let key_text = format_field_key(k);
                    let child = format_coverage_witness(w, viewer, store, enum_table, data_table);
                    format!("{key_text}: {child}")
                })
                .collect();
            if *has_rest {
                parts.push("...".to_string());
            }
            if parts.is_empty() {
                "{}".to_string()
            } else {
                format!("{{ {} }}", parts.join(", "))
            }
        }
        CoverageWitness::Sequence { elements, open_tail } => {
            let mut parts: Vec<String> = elements
                .iter()
                .map(|w| format_coverage_witness(w, viewer, store, enum_table, data_table))
                .collect();
            if *open_tail {
                parts.push("...".to_string());
            }
            format!("[{}]", parts.join(", "))
        }
        CoverageWitness::MapEmpty => "Map {}".to_string(),
        CoverageWitness::MapNonEmpty => "Map { ... }".to_string(),
        CoverageWitness::TypeTest { target, inner } => {
            let ty_text = crate::TypePresenter::new(store).present_type(*target);
            let inner_text = format_coverage_witness(inner, viewer, store, enum_table, data_table);
            if inner_text == "_" {
                format!("is {ty_text}")
            } else {
                format!("({inner_text}) is {ty_text}")
            }
        }
        CoverageWitness::Opaque(_) => "_".to_string(),
    }
}

/// Formats a list of witnesses, deduplicating identical viewer-filtered renderings.
pub fn format_coverage_witnesses(
    witnesses: &[CoverageWitness],
    viewer: Option<&ModuleId>,
    store: &TypeStore,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&DataSemanticTable>,
) -> Vec<String> {
    let mut out = Vec::new();
    for w in witnesses {
        let formatted = format_coverage_witness(w, viewer, store, enum_table, data_table);
        if !out.contains(&formatted) {
            out.push(formatted);
        }
    }
    out
}

fn format_variant_with_fields(
    info: &VariantInfo,
    fields: &[CoverageWitness],
    is_same_module: bool,
    viewer: Option<&ModuleId>,
    store: &TypeStore,
    enum_table: Option<&EnumSemanticTable>,
    data_table: Option<&DataSemanticTable>,
) -> String {
    let selector = match info.projected_selector() {
        Ok(s) if !is_same_module => s,
        _ => info.id.selector.clone(),
    };
    let SelectorBase::Named(base_name) = &selector.base else {
        return "_".to_string();
    };
    if info.is_singleton() {
        return base_name.clone();
    }
    if !is_same_module && info.visibility.payload != MemberVisibility::Public {
        return format!("{base_name}(...)");
    }
    let mut parts = Vec::new();
    for (idx, field) in info.projected_fields() {
        let child = fields
            .get(idx)
            .map(|w| format_coverage_witness(w, viewer, store, enum_table, data_table))
            .unwrap_or_else(|| "_".to_string());
        match &field.external_label {
            Some(label) => parts.push(format!("{label}: {child}")),
            None => parts.push(child),
        }
    }
    format!("{base_name}({})", parts.join(", "))
}

fn format_field_key(key: &FieldKey) -> String {
    match key {
        FieldKey::Symbol(s) => s.to_string(),
        FieldKey::String(s) => format!("{s:?}"),
        FieldKey::Int(n) => n.to_bigint().to_string(),
        FieldKey::Bool(b) => b.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scalar::StaticInt;
    use telos_common::selector::{Selector, SelectorPattern};

    #[test]
    fn formats_scalar_collection_and_selector_witnesses_without_panic() {
        let store = TypeStore::new();
        let cases = vec![
            (CoverageWitness::Wildcard, "_"),
            (CoverageWitness::Bool(true), "true"),
            (CoverageWitness::Char('a'), "'a'"),
            (CoverageWitness::CharRange { lo: 'a', hi: 'z' }, "'a'..='z'"),
            (CoverageWitness::Int(StaticInt::Small(42)), "42"),
            (
                CoverageWitness::IntRange {
                    lo: None,
                    hi: Some(StaticInt::Small(0)),
                },
                "..=0",
            ),
            (
                CoverageWitness::IntRange {
                    lo: Some(StaticInt::Small(1)),
                    hi: None,
                },
                "1..",
            ),
            (CoverageWitness::Selector(Selector::getter("foo").unwrap()), "#foo"),
            (CoverageWitness::SelectorPattern(SelectorPattern::everything()), "#..."),
            (CoverageWitness::MapEmpty, "Map {}"),
            (CoverageWitness::MapNonEmpty, "Map { ... }"),
            (
                CoverageWitness::Sequence {
                    elements: Box::new([CoverageWitness::Int(StaticInt::Small(1))]),
                    open_tail: true,
                },
                "[1, ...]",
            ),
            (
                CoverageWitness::Record {
                    fields: Box::new([(FieldKey::symbol("a"), CoverageWitness::Bool(false))]),
                    has_rest: true,
                },
                "{ a: false, ... }",
            ),
            (
                CoverageWitness::Tuple {
                    positional: Box::new([CoverageWitness::Wildcard]),
                    pos_open: true,
                    labeled: Box::new([("k".into(), CoverageWitness::Wildcard)]),
                    lab_open: false,
                },
                "(_, *_, k: _)",
            ),
        ];
        for (witness, expected) in cases {
            assert_eq!(format_coverage_witness(&witness, None, &store, None, None), expected);
        }
    }
}
