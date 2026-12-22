//! Host-side runtime expectation observer for `@expect` / `@expect.type.runtime` / `@expect.class`.
//!
//! Operates strictly synchronously on live, stack-rooted `Value`s without
//! invoking guest code, overloaded `==`, or retaining guest `Value` / `ObjRef`
//! handles across safepoints.

use crate::typing::handle::RuntimeTypeRef;
use crate::typing::reify::runtime_type_of_value;
use crate::typing::relation::type_form_equal;
use crate::value::{OptionCase, Value};
use crate::vm::VM;
use std::collections::BTreeMap;
use telos_common::range::SourceRange;
use telos_semantic::expectations::{ExpectTolerance, ExpectValuePattern, FloatPattern};

const MAX_MATCH_DEPTH: usize = 64;

/// Per-site execution and match counters.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SiteCounters {
    pub attempted: u64,
    pub executed: u64,
    pub matched: u64,
    pub first_mismatch: Option<Box<str>>,
    pub terminal: Option<Box<str>>,
}

/// Host oracle attached to an instrumented runtime observation site.
#[derive(Clone, Debug)]
pub enum RuntimeExpectationOracle {
    Value {
        pattern: ExpectValuePattern,
        tolerance: Option<ExpectTolerance>,
    },
    TypeRuntime {
        expected: RuntimeTypeRef,
    },
    /// An independently resolved expectation type, not a guest program root.
    /// It is installed only in a detached registry for comparison.
    IsolatedTypeRuntime {
        bundle: std::sync::Arc<telos_type_meta::SemanticMetadataBundle>,
        form: telos_type_meta::type_node::TypeNodeId,
    },
    Class {
        expected_name: Box<str>,
    },
}

/// Authenticated observation site registered before VM execution.
#[derive(Clone, Debug)]
pub struct RegisteredObservationSite {
    pub site_id: u32,
    pub range: SourceRange,
    pub oracles: Vec<RuntimeExpectationOracle>,
}

/// Host observer receiving synchronous `Bytecode::ObserveSite(site_id)` events.
#[derive(Clone, Debug, Default)]
pub struct ExpectationObserver {
    sites: BTreeMap<u32, RegisteredObservationSite>,
    counters: BTreeMap<u32, SiteCounters>,
}

impl ExpectationObserver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers an observation site and initializes its zeroed counters.
    pub fn register_site(&mut self, site: RegisteredObservationSite) {
        let id = site.site_id;
        self.sites.insert(id, site);
        self.counters.entry(id).or_default();
    }

    /// Returns the counters for a registered site.
    pub fn counters(&self, site_id: u32) -> Option<&SiteCounters> {
        self.counters.get(&site_id)
    }

    /// Returns all registered `(SourceRange -> site_id)` pairs for compiler instrumentation.
    pub fn site_ranges(&self) -> BTreeMap<SourceRange, u32> {
        self.sites.iter().map(|(&id, site)| (site.range, id)).collect()
    }

    /// Returns all site counters.
    pub fn all_counters(&self) -> &BTreeMap<u32, SiteCounters> {
        &self.counters
    }

    /// Evaluates all oracles for `site_id` against the live stack-rooted `value`.
    ///
    /// Never executes guest code or retains `Value` / `ObjRef` past this call.
    pub fn observe(&mut self, vm: &mut VM, site_id: u32, value: Value) {
        let Some(site) = self.sites.get(&site_id).cloned() else {
            let entry = self.counters.entry(site_id).or_default();
            if entry.terminal.is_none() {
                entry.terminal = Some(format!("unregistered observation site {site_id}").into_boxed_str());
            }
            return;
        };

        let entry = self.counters.entry(site_id).or_default();
        let Some(next_exec) = entry.executed.checked_add(1) else {
            if entry.terminal.is_none() {
                entry.terminal = Some("observation execution counter overflow".into());
            }
            return;
        };
        entry.executed = next_exec;

        let mut all_matched = true;
        let mut mismatch_reason: Option<String> = None;

        for oracle in &site.oracles {
            let result = match oracle {
                RuntimeExpectationOracle::Value { pattern, tolerance } => {
                    match_value_in_place(vm, value, pattern, *tolerance, 0)
                }
                RuntimeExpectationOracle::TypeRuntime { expected } => {
                    let actual = runtime_type_of_value(vm, value);
                    match type_form_equal(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual, *expected) {
                        Some(true) => Ok(()),
                        Some(false) => Err(format!("runtime type mismatch: expected {expected:?}, got {actual:?}")),
                        None => Err("runtime type relation unavailable".to_string()),
                    }
                }
                RuntimeExpectationOracle::IsolatedTypeRuntime { bundle, form } => {
                    let actual = runtime_type_of_value(vm, value);
                    // Never publish expectation-only metadata into the VM's live
                    // registry: that could affect dispatch or conformance.
                    let mut registry = vm.typing_registry.clone();
                    let pool = crate::typing::handle::MetadataPoolId(registry.pool_count() as u32);
                    registry.register_pool(crate::typing::loader::LoadedSemanticMetadata::new(pool, bundle.clone()));
                    let expected = RuntimeTypeRef::Base { pool, node: *form };
                    match type_form_equal(&vm.runtime_typing_context, &registry, &vm.heap, actual, expected) {
                        Some(true) => Ok(()),
                        Some(false) => Err(format!(
                            "runtime type mismatch: expected {}, got {}",
                            crate::typing::inspect::display(&vm.runtime_typing_context, &registry, &vm.heap, expected),
                            crate::typing::inspect::display(&vm.runtime_typing_context, &registry, &vm.heap, actual),
                        )),
                        None => Err("runtime type relation unavailable".to_string()),
                    }
                }
                RuntimeExpectationOracle::Class { expected_name } => {
                    let class_ref = value.class(vm);
                    let actual_name = vm.heap.class(class_ref).name.clone();
                    if actual_name.as_str() == expected_name.as_ref() {
                        Ok(())
                    } else {
                        Err(format!("expected class `{expected_name}`, got `{actual_name}`"))
                    }
                }
            };

            if let Err(reason) = result {
                all_matched = false;
                if mismatch_reason.is_none() {
                    mismatch_reason = Some(reason);
                }
            }
        }

        let entry = self.counters.entry(site_id).or_default();
        if all_matched {
            if let Some(next_matched) = entry.matched.checked_add(1) {
                entry.matched = next_matched;
            } else if entry.terminal.is_none() {
                entry.terminal = Some("observation match counter overflow".into());
            }
        } else if entry.first_mismatch.is_none() {
            entry.first_mismatch = mismatch_reason.map(String::into_boxed_str);
        }
    }

    /// Enforces non-vacuous execution (`executed >= 1`) and universal match (`matched == executed`)
    /// across all registered sites.
    pub fn verify_all_non_vacuous(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        for (&site_id, site) in &self.sites {
            let counters = self.counters.get(&site_id).cloned().unwrap_or_default();
            if let Some(term) = &counters.terminal {
                errors.push(format!("site {site_id} ({:?}): terminal error: {term}", site.range));
            } else if counters.executed == 0 {
                errors.push(format!(
                    "site {site_id} ({:?}): vacuous observation (executed_count == 0)",
                    site.range
                ));
            } else if counters.matched != counters.executed {
                let detail = counters
                    .first_mismatch
                    .as_deref()
                    .unwrap_or("value mismatch");
                errors.push(format!(
                    "site {site_id} ({:?}): matched {}/{} occurrences ({detail})",
                    site.range, counters.matched, counters.executed
                ));
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Immediate in-place GC-free structural matcher.
///
/// Never allocates on the VM heap, never triggers GC, and never calls guest methods.
pub fn match_value_in_place(
    vm: &VM,
    value: Value,
    pattern: &ExpectValuePattern,
    tolerance: Option<ExpectTolerance>,
    depth: usize,
) -> Result<(), String> {
    if depth >= MAX_MATCH_DEPTH {
        return Err("expectation pattern match exceeded maximum depth".to_string());
    }

    match pattern {
        ExpectValuePattern::Unit => {
            if value.is_unit() {
                Ok(())
            } else {
                Err(format!("expected Unit, got {}", value.type_name()))
            }
        }
        ExpectValuePattern::Bool(expected) => {
            if value.as_bool() == Some(*expected) {
                Ok(())
            } else {
                Err(format!("expected Bool({expected}), got {}", value.type_name()))
            }
        }
        ExpectValuePattern::Int(expected) => {
            if let Some(actual) = value.as_int() {
                if num_bigint::BigInt::from(actual) == *expected {
                    Ok(())
                } else {
                    Err(format!("expected Int({expected}), got Int({actual})"))
                }
            } else if let Some(obj_ref) = value.as_obj()
                && let Some(actual) = vm.heap.as_large_int(obj_ref)
            {
                if actual == expected {
                    Ok(())
                } else {
                    Err(format!("expected Int({expected}), got Int({actual})"))
                }
            } else {
                Err(format!("expected Int({expected}), got {}", value.type_name()))
            }
        }
        ExpectValuePattern::Float(fp) => {
            let Some(actual) = value.as_float() else {
                return Err(format!("expected Float({fp:?}), got {}", value.type_name()));
            };
            match fp {
                FloatPattern::NaN => {
                    if actual.is_nan() {
                        Ok(())
                    } else {
                        Err(format!("expected NaN, got Float({actual})"))
                    }
                }
                FloatPattern::PosInf => {
                    if actual == f64::INFINITY {
                        Ok(())
                    } else {
                        Err(format!("expected +inf, got Float({actual})"))
                    }
                }
                FloatPattern::NegInf => {
                    if actual == f64::NEG_INFINITY {
                        Ok(())
                    } else {
                        Err(format!("expected -inf, got Float({actual})"))
                    }
                }
                FloatPattern::Exact(expected) => {
                    if let Some(tol) = tolerance {
                        let (amount, budget) = match tol {
                            ExpectTolerance::Absolute(amount) => (amount, amount),
                            ExpectTolerance::Relative(amount) => (amount, amount * expected.abs()),
                        };
                        if !amount.is_finite() || amount < 0.0 {
                            return Err(format!("invalid tolerance `{amount}`"));
                        }
                        let matches = match tol {
                            ExpectTolerance::Relative(_) if *expected == 0.0 => actual.to_bits() == expected.to_bits(),
                            _ => actual.is_finite() && expected.is_finite() && budget.is_finite() && (actual - expected).abs() <= budget,
                        };
                        if matches {
                            Ok(())
                        } else {
                            Err(format!(
                                "expected Float({expected}) within tolerance {tol:?}, got Float({actual})"
                            ))
                        }
                    } else if actual.to_bits() == expected.to_bits() {
                        Ok(())
                    } else {
                        Err(format!("expected Float({expected}), got Float({actual})"))
                    }
                }
            }
        }
        ExpectValuePattern::String(expected) => {
            if let Some(obj_ref) = value.as_obj()
                && let Some(actual) = vm.heap.as_string(obj_ref)
            {
                if actual.as_str() == expected.as_ref() {
                    Ok(())
                } else {
                    Err(format!("expected String({expected:?}), got String({:?})", actual.as_str()))
                }
            } else {
                Err(format!("expected String({expected:?}), got {}", value.type_name()))
            }
        }
        ExpectValuePattern::Symbol(expected) => {
            if let Some(sym) = value.symbol_value() {
                let actual = vm.resolve_symbol(sym);
                if actual == expected.as_ref() {
                    Ok(())
                } else {
                    Err(format!("expected Symbol(#{expected}), got Symbol(#{actual})"))
                }
            } else {
                Err(format!("expected Symbol(#{expected}), got {}", value.type_name()))
            }
        }
        ExpectValuePattern::OptionNone => match vm.option_case_value(value) {
            OptionCase::None => Ok(()),
            OptionCase::Some(_) => Err("expected None, got Some(...)".to_string()),
            OptionCase::NotOption => Err(format!("expected None, got {}", value.type_name())),
        },
        ExpectValuePattern::OptionSome(inner_pat) => match vm.option_case_value(value) {
            OptionCase::Some(inner_val) => match_value_in_place(vm, inner_val, inner_pat, tolerance, depth + 1),
            OptionCase::None => Err("expected Some(...), got None".to_string()),
            OptionCase::NotOption => Err(format!("expected Some(...), got {}", value.type_name())),
        },
        ExpectValuePattern::Tuple(expected_elems) => {
            let Some(view) = vm.tuple_view_value(value) else {
                return Err(format!("expected Tuple, got {}", value.type_name()));
            };
            let expected_pos_count = expected_elems.iter().filter(|e| e.label.is_none()).count();
            let expected_lab_count = expected_elems.len() - expected_pos_count;
            if view.positional_len() != expected_pos_count || view.labeled_len() != expected_lab_count {
                return Err(format!(
                    "expected Tuple(pos={expected_pos_count}, lab={expected_lab_count}), got Tuple(pos={}, lab={})",
                    view.positional_len(),
                    view.labeled_len()
                ));
            }
            let labels = view.labels();
            let mut pos_idx = 0usize;
            let mut lab_idx = 0usize;
            for elem in expected_elems {
                match &elem.label {
                    None => {
                        let actual_val = view.get(pos_idx).ok_or_else(|| "missing positional tuple lane".to_string())?;
                        match_value_in_place(vm, actual_val, &elem.pattern, tolerance, depth + 1)?;
                        pos_idx += 1;
                    }
                    Some(expected_label) => {
                        let actual_sym = labels.get(lab_idx).ok_or_else(|| "missing labeled tuple lane".to_string())?;
                        let actual_label = vm.resolve_symbol(*actual_sym);
                        if actual_label != expected_label.as_ref() {
                            return Err(format!(
                                "expected tuple label `{expected_label}` at labeled slot {lab_idx}, got `{actual_label}`"
                            ));
                        }
                        let actual_val = view
                            .get(view.positional_len() + lab_idx)
                            .ok_or_else(|| "missing labeled tuple value".to_string())?;
                        match_value_in_place(vm, actual_val, &elem.pattern, tolerance, depth + 1)?;
                        lab_idx += 1;
                    }
                }
            }
            Ok(())
        }
        ExpectValuePattern::List(expected_elems) => {
            let Some(obj_ref) = value.as_obj() else {
                return Err(format!("expected List, got {}", value.type_name()));
            };
            let Some(list) = vm.heap.as_list(obj_ref) else {
                return Err(format!("expected List, got {}", value.type_name()));
            };
            let elements = list.elements();
            if elements.len() != expected_elems.len() {
                return Err(format!(
                    "expected List of length {}, got length {}",
                    expected_elems.len(),
                    elements.len()
                ));
            }
            for (actual_val, expected_pat) in elements.iter().zip(expected_elems.iter()) {
                match_value_in_place(vm, *actual_val, expected_pat, tolerance, depth + 1)?;
            }
            Ok(())
        }
    }
}
