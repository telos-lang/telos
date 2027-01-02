//! Runtime executor for compiler-owned console printing, debugging,
//! pretty-printing, and interpolation-fusion intrinsics.
//!
//! Enforces the three non-negotiable VM invariants from
//! `intrinsic-lowering-and-vm.md` §3:
//! 1. **GC Root Safety:** all operand values remain rooted on `vm.stack[base..]`
//!    for the entire duration of formatting.
//! 2. **Re-Entrancy Isolation:** bytes are assembled into a stack-local
//!    `Vec<u8>` and emitted in a single atomic `RuntimeOutput::write`.
//! 3. **Cooperative Fiber Invariant (ADR-0030):** `Fast*` canonical witnesses
//!    never increment `native_reentry_depth`.

use crate::error::PhResult;
use crate::heap::Object;
use crate::value::Value;
use crate::vm::VM;
use std::io::Write as _;
pub use telos_semantic::console_intrinsic::{FormatAlign, FormatSign, FormatSpec, FormatType};

/// Destination sink for an [`ExecutableIntrinsicSpec`] invocation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IoStreamTarget {
    Stdout,
    Stderr,
    /// Top-most option slot on the operand stack holds a `TextWriter` value.
    StackWriter,
    /// Returns a newly allocated `Object::Str`.
    ReturnString,
}

/// Per-argument dispatch strategy specialized at lowering time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArgFormatDispatch {
    // Canonical Universe witnesses — formatted directly in Rust, zero Telos frame,
    // zero `native_reentry_depth` increment, zero heap allocation.
    FastString,
    FastSubstring,
    FastInt,
    FastFloat,
    FastBool,
    FastChar,
    // Plain `class` without explicit `impl Debug`.
    StructuralDebug,
    // Runtime `Dynamic` boundary dispatch.
    DynamicDisplayFallback,
    DynamicDebugFallback,
}

/// Source-site metadata captured for `dbg(...)` calls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugSiteMetadata {
    pub file: Box<str>,
    pub line: u32,
    pub column: u32,
    pub expr_sources: Box<[Box<str>]>,
}

impl DebugSiteMetadata {
    /// Dynamic metadata used for indirect `&dbg` family invocations.
    pub fn dynamic() -> Self {
        Self {
            file: "<dynamic>".into(),
            line: 0,
            column: 0,
            expr_sources: Box::new([]),
        }
    }
}

/// Color mode for pretty-printing and width-aware `dbg`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ExecutableColorMode {
    #[default]
    Auto,
    Always,
    Never,
}

/// Resolved pretty-printer configuration carried in an intrinsic spec.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutablePrettyConfig {
    pub indent: u32,
    pub width: Option<u32>,
    pub depth: Option<u32>,
    pub compact: bool,
    pub expand: bool,
    pub sort_keys: bool,
    pub max_items: Option<u32>,
    pub max_string_length: Option<u32>,
    pub color: ExecutableColorMode,
}

impl Default for ExecutablePrettyConfig {
    fn default() -> Self {
        Self {
            indent: 2,
            width: None,
            depth: None,
            compact: false,
            expand: false,
            sort_keys: false,
            max_items: None,
            max_string_length: None,
            color: ExecutableColorMode::Auto,
        }
    }
}

/// Immutable, serializable intrinsic specification stored in executable chunks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableIntrinsicSpec {
    Print {
        stream: IoStreamTarget,
        separator: Option<Box<str>>,
        terminator: Option<Box<str>>,
        force_flush: Option<bool>,
        discard_result: bool,
        arg_plans: Box<[ArgFormatDispatch]>,
    },
    PrintFused {
        stream: IoStreamTarget,
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
        terminator: Box<str>,
        force_flush: bool,
        discard_result: bool,
    },
    FormatInterpolated {
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
    },
    WriteFused {
        literals: Box<[Box<str>]>,
        holes: Box<[(ArgFormatDispatch, FormatSpec)]>,
    },
    Dbg {
        site: DebugSiteMetadata,
        has_label: bool,
        arg_plans: Box<[ArgFormatDispatch]>,
    },
    Pretty {
        stream: IoStreamTarget,
        base_config: ExecutablePrettyConfig,
        arg_plan: ArgFormatDispatch,
        discard_result: bool,
    },
}

/// Writes a single `Value` into `buf` according to `plan` without bumping
/// `native_reentry_depth` on `Fast*` lanes.
pub fn write_value_with_plan(vm: &mut VM, value: Value, plan: &ArgFormatDispatch, buf: &mut Vec<u8>) -> PhResult<()> {
    match plan {
        ArgFormatDispatch::FastString => {
            if let Some(obj) = value.as_obj()
                && let Object::Str(s) = vm.heap.get(obj)
            {
                buf.extend_from_slice(s.as_str().as_bytes());
                return Ok(());
            }
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::FastSubstring => {
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::FastInt => {
            if let Some(n) = value.as_int() {
                let mut tmp = itoa_buf();
                let _ = std::fmt::Write::write_fmt(&mut tmp, format_args!("{n}"));
                buf.extend_from_slice(tmp.as_bytes());
                return Ok(());
            }
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::FastFloat => {
            if let Some(f) = value.as_float() {
                let rendered = format_float_display(f);
                buf.extend_from_slice(rendered.as_bytes());
                return Ok(());
            }
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::FastBool => {
            if let Some(b) = value.as_bool() {
                buf.extend_from_slice(if b { b"true" } else { b"false" });
                return Ok(());
            }
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::FastChar => {
            if let Some(c) = value.as_char() {
                let mut utf8 = [0u8; 4];
                buf.extend_from_slice(c.encode_utf8(&mut utf8).as_bytes());
                return Ok(());
            }
            buf.extend_from_slice(value.to_string(vm).as_bytes());
        }
        ArgFormatDispatch::StructuralDebug => {
            let cfg = ExecutablePrettyConfig {
                color: ExecutableColorMode::Never,
                ..Default::default()
            };
            let rendered = crate::value::pretty::format_value_pretty_for_sink(vm, value, &cfg, false, None);
            buf.extend_from_slice(rendered.as_bytes());
        }
        ArgFormatDispatch::DynamicDebugFallback => {
            let cfg = ExecutablePrettyConfig {
                color: ExecutableColorMode::Never,
                ..Default::default()
            };
            let rendered = crate::value::pretty::format_value_pretty_with_dispatch(vm, value, &cfg, false, None)?;
            buf.extend_from_slice(rendered.as_bytes());
        }
        ArgFormatDispatch::DynamicDisplayFallback => {
            if let Some(obj) = value.as_obj()
                && let Object::Str(s) = vm.heap.get(obj)
            {
                buf.extend_from_slice(s.as_str().as_bytes());
                return Ok(());
            }
            if let Some(c) = value.as_char() {
                let mut utf8 = [0u8; 4];
                buf.extend_from_slice(c.encode_utf8(&mut utf8).as_bytes());
                return Ok(());
            }
            if let Some(n) = value.as_int() {
                let mut tmp = itoa_buf();
                let _ = std::fmt::Write::write_fmt(&mut tmp, format_args!("{n}"));
                buf.extend_from_slice(tmp.as_bytes());
                return Ok(());
            }
            if let Some(f) = value.as_float() {
                let rendered = format_float_display(f);
                buf.extend_from_slice(rendered.as_bytes());
                return Ok(());
            }
            if let Some(b) = value.as_bool() {
                buf.extend_from_slice(if b { b"true" } else { b"false" });
                return Ok(());
            }
            if let Some(obj) = value.as_obj()
                && let Object::Array(array) = vm.heap.get(obj)
            {
                let elems: Vec<Value> = array.elements().to_vec();
                buf.push(b'[');
                for (idx, elem) in elems.into_iter().enumerate() {
                    if idx > 0 {
                        buf.extend_from_slice(b", ");
                    }
                    write_value_with_plan(vm, elem, &ArgFormatDispatch::DynamicDisplayFallback, buf)?;
                }
                buf.push(b']');
                return Ok(());
            }
            let needs_telos_dispatch = value.is_existential() || nominal_behavior_class(vm, value).is_some();
            if needs_telos_dispatch {
                if let Some(rendered) = try_display_format(vm, value)? {
                    buf.extend_from_slice(rendered.as_bytes());
                    return Ok(());
                }
                let cfg = ExecutablePrettyConfig {
                    color: ExecutableColorMode::Never,
                    ..Default::default()
                };
                if nominal_behavior_class(vm, value).is_some() {
                    let mut ancestors = Vec::with_capacity(16);
                    if let Some(_doc) = try_debug_format_doc(vm, value, &cfg, 0, &mut ancestors)? {
                        let rendered = crate::value::pretty::format_value_pretty_with_dispatch(vm, value, &cfg, false, None)?;
                        buf.extend_from_slice(rendered.as_bytes());
                        return Ok(());
                    }
                }
                if value.is_existential() || value.as_obj().is_some_and(|obj| matches!(vm.heap.get(obj), Object::Instance(_))) {
                    match value.to_display_string(vm) {
                        Ok(rendered) => {
                            buf.extend_from_slice(rendered.as_bytes());
                            return Ok(());
                        }
                        Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
                        Err(_) => {}
                    }
                }
            }
            let cfg = ExecutablePrettyConfig {
                color: ExecutableColorMode::Never,
                ..Default::default()
            };
            let rendered = crate::value::pretty::format_value_pretty_for_sink(vm, value, &cfg, false, None);
            buf.extend_from_slice(rendered.as_bytes());
        }
    }
    Ok(())
}

/// Writes a single `Value` into `buf` applying `plan` and a parsed [`FormatSpec`].
pub fn write_value_with_spec(vm: &mut VM, value: Value, plan: &ArgFormatDispatch, spec: &FormatSpec, buf: &mut Vec<u8>) -> PhResult<()> {
    if *spec == FormatSpec::default() {
        return write_value_with_plan(vm, value, plan, buf);
    }

    let mut sign_prefix = "";
    let mut alt_prefix = "";
    let body: String;
    let mut is_numeric = false;
    let mut is_non_finite = false;

    match spec.fmt_type {
        FormatType::Debug => {
            let cfg = if spec.alternate {
                ExecutablePrettyConfig {
                    indent: 2,
                    width: Some(80),
                    compact: false,
                    expand: true,
                    color: ExecutableColorMode::Never,
                    ..Default::default()
                }
            } else {
                ExecutablePrettyConfig {
                    compact: true,
                    expand: false,
                    color: ExecutableColorMode::Never,
                    ..Default::default()
                }
            };
            body = crate::value::pretty::format_value_pretty_with_dispatch(vm, value, &cfg, false, None)?;
        }
        FormatType::LowerHex | FormatType::UpperHex | FormatType::Binary | FormatType::Octal => {
            let n = value
                .as_int()
                .ok_or(crate::error::PhError::StrError("radix format specifier requires an Int"))?;
            is_numeric = true;
            if n < 0 {
                sign_prefix = "-";
            } else if spec.sign == Some(FormatSign::Plus) {
                sign_prefix = "+";
            }
            let mag = n.unsigned_abs();
            match spec.fmt_type {
                FormatType::LowerHex => {
                    if spec.alternate {
                        alt_prefix = "0x";
                    }
                    body = format!("{mag:x}");
                }
                FormatType::UpperHex => {
                    if spec.alternate {
                        alt_prefix = "0X";
                    }
                    body = format!("{mag:X}");
                }
                FormatType::Binary => {
                    if spec.alternate {
                        alt_prefix = "0b";
                    }
                    body = format!("{mag:b}");
                }
                FormatType::Octal => {
                    if spec.alternate {
                        alt_prefix = "0o";
                    }
                    body = format!("{mag:o}");
                }
                _ => unreachable!(),
            }
        }
        FormatType::LowerExp | FormatType::UpperExp => {
            let f = value
                .as_float()
                .ok_or(crate::error::PhError::StrError("exponent format specifier requires a Float"))?;
            is_numeric = true;
            if f.is_nan() {
                is_non_finite = true;
                body = "NaN".to_string();
            } else if f.is_infinite() {
                is_non_finite = true;
                if f.is_sign_negative() {
                    sign_prefix = "-";
                } else if spec.sign == Some(FormatSign::Plus) {
                    sign_prefix = "+";
                }
                body = "Infinity".to_string();
            } else {
                if f.is_sign_negative() {
                    sign_prefix = "-";
                } else if spec.sign == Some(FormatSign::Plus) {
                    sign_prefix = "+";
                }
                let abs_f = f.abs();
                body = match (spec.fmt_type, spec.precision) {
                    (FormatType::LowerExp, Some(p)) => format!("{abs_f:.prec$e}", prec = p as usize),
                    (FormatType::UpperExp, Some(p)) => format!("{abs_f:.prec$E}", prec = p as usize),
                    (FormatType::LowerExp, None) => format!("{abs_f:e}"),
                    (FormatType::UpperExp, None) => format!("{abs_f:E}"),
                    _ => unreachable!(),
                };
            }
        }
        FormatType::Default => {
            if let Some(f) = value.as_float() {
                is_numeric = true;
                if f.is_nan() {
                    is_non_finite = true;
                    body = "NaN".to_string();
                } else if f.is_infinite() {
                    is_non_finite = true;
                    if f.is_sign_negative() {
                        sign_prefix = "-";
                    } else if spec.sign == Some(FormatSign::Plus) {
                        sign_prefix = "+";
                    }
                    body = "Infinity".to_string();
                } else {
                    if f.is_sign_negative() {
                        sign_prefix = "-";
                    } else if spec.sign == Some(FormatSign::Plus) {
                        sign_prefix = "+";
                    }
                    let abs_f = f.abs();
                    body = match spec.precision {
                        Some(p) => format!("{abs_f:.prec$}", prec = p as usize),
                        None => format_float_display(abs_f),
                    };
                }
            } else if let Some(n) = value.as_int() {
                is_numeric = true;
                if n < 0 {
                    sign_prefix = "-";
                } else if spec.sign == Some(FormatSign::Plus) {
                    sign_prefix = "+";
                }
                body = format!("{}", n.unsigned_abs());
            } else {
                let mut raw = Vec::new();
                write_value_with_plan(vm, value, plan, &mut raw)?;
                let text = String::from_utf8_lossy(&raw);
                body = match spec.precision {
                    Some(p) => text.chars().take(p as usize).collect(),
                    None => text.into_owned(),
                };
            }
        }
    }

    let content_len = sign_prefix.len() + alt_prefix.len() + body.chars().count();
    let Some(width) = spec.width.map(|w| w as usize) else {
        buf.extend_from_slice(sign_prefix.as_bytes());
        buf.extend_from_slice(alt_prefix.as_bytes());
        buf.extend_from_slice(body.as_bytes());
        return Ok(());
    };
    if content_len >= width {
        buf.extend_from_slice(sign_prefix.as_bytes());
        buf.extend_from_slice(alt_prefix.as_bytes());
        buf.extend_from_slice(body.as_bytes());
        return Ok(());
    }

    let pad = width - content_len;
    let use_zero_pad = spec.zero_pad && spec.align.is_none() && is_numeric && !is_non_finite;
    if use_zero_pad {
        buf.extend_from_slice(sign_prefix.as_bytes());
        buf.extend_from_slice(alt_prefix.as_bytes());
        for _ in 0..pad {
            buf.push(b'0');
        }
        buf.extend_from_slice(body.as_bytes());
        return Ok(());
    }

    let fill_char = spec.fill.unwrap_or(if spec.zero_pad && is_numeric && !is_non_finite { '0' } else { ' ' });
    let mut fill_utf8 = [0u8; 4];
    let fill_bytes = fill_char.encode_utf8(&mut fill_utf8).as_bytes();
    let align = spec.align.unwrap_or(if is_numeric { FormatAlign::Right } else { FormatAlign::Left });
    match align {
        FormatAlign::Left => {
            buf.extend_from_slice(sign_prefix.as_bytes());
            buf.extend_from_slice(alt_prefix.as_bytes());
            buf.extend_from_slice(body.as_bytes());
            for _ in 0..pad {
                buf.extend_from_slice(fill_bytes);
            }
        }
        FormatAlign::Right => {
            for _ in 0..pad {
                buf.extend_from_slice(fill_bytes);
            }
            buf.extend_from_slice(sign_prefix.as_bytes());
            buf.extend_from_slice(alt_prefix.as_bytes());
            buf.extend_from_slice(body.as_bytes());
        }
        FormatAlign::Center => {
            let left = pad / 2;
            let right = pad - left;
            for _ in 0..left {
                buf.extend_from_slice(fill_bytes);
            }
            buf.extend_from_slice(sign_prefix.as_bytes());
            buf.extend_from_slice(alt_prefix.as_bytes());
            buf.extend_from_slice(body.as_bytes());
            for _ in 0..right {
                buf.extend_from_slice(fill_bytes);
            }
        }
    }
    Ok(())
}

fn nominal_behavior_class(vm: &VM, value: Value) -> Option<crate::heap::ClassId> {
    let obj = value.as_obj()?;
    match vm.heap.get(obj) {
        Object::Instance(inst) => Some(inst.class),
        Object::Data(data) => vm.data_registry.descriptor(data.descriptor).map(|d| d.behavior_class),
        Object::AdtCase(case) => vm.adt_registry.variant_descriptor(case.variant).map(|d| d.behavior_class),
        _ => None,
    }
}

/// Attempts to format `value` through its `Display::format(_ writer: TextWriter)`
/// implementation using a fresh `universe.text.builder::StringBuilder`.
/// Returns `Ok(None)` when `value` has no `format(_)` method/witness or when
/// `StringBuilder` is unavailable in the active VM bootstrap tier.
/// Resolves the detached witness method object for `trait_name::selector` on
/// `target_class`, falling back to canonical `conformance_witness_plans` when
/// the VM was hydrated from a `.telosc` artifact rather than compiled from source.
fn lookup_trait_witness_method(
    vm: &mut VM,
    target_class: crate::heap::ClassId,
    trait_name: &str,
    selector: &telos_common::selector::Selector,
    is_display: bool,
) -> Option<crate::heap::ObjRef> {
    let (defining_module, class_name) = {
        let cls = vm.heap.class(target_class);
        (cls.defining_module.clone(), cls.name.clone())
    };
    let key = (defining_module.clone(), class_name.clone());
    let cached = {
        let table = if is_display {
            &vm.display_witness_callables
        } else {
            &vm.debug_witness_callables
        };
        table.get(&key).cloned()
    };
    if let Some(cid) = cached {
        return vm.detached_method_objects.get(&cid).copied();
    }
    // A case's behavior class is not the declaration that owns an
    // explicit Debug conformance. Keep the case as the dispatch/cache
    // key, but look up its enclosing declaration in the checked plans.
    let case_owner = if is_display {
        None
    } else {
        vm.adt_registry
            .variant_by_class(target_class)
            .and_then(|variant| vm.adt_registry.variant_descriptor(variant))
            .map(|case| &case.semantic_id.owner)
    };
    let (target_module, class_name) = match case_owner {
        Some(owner) => (&owner.module, owner.name.as_ref()),
        None => (defining_module.as_ref()?, class_name.as_str()),
    };
    let mut found: Option<telos_semantic::CallableId> = None;
    let format_module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("text").expect("text"),
        telos_modules::ModuleComponent::from_identifier("format").expect("format"),
    ]));
    let is_target_trait = |decl: &telos_semantic::identity::DeclarationId| decl.name.as_ref() == trait_name && decl.module == format_module;
    for snapshot in vm.typing_registry.semantic_snapshots() {
        for (_head, plan) in snapshot.conformance_witness_plans.iter() {
            if !is_target_trait(&plan.trait_ref_template.declaration) {
                continue;
            }
            let Some(origin) = snapshot.store.nominal_origin_declaration(plan.target_template) else {
                continue;
            };
            if &origin.module != target_module || origin.name.as_ref() != class_name {
                continue;
            }
            // A class key alone cannot select a conditional implementation
            // or prove membership in an applied or case-specific target.
            if case_owner.is_some()
                && (!matches!(snapshot.store.get(plan.target_template), telos_semantic::types::store::TypeData::Nominal { .. })
                    || !matches!(plan.completeness, telos_semantic::impls::ConformanceCompleteness::Complete)
                    || plan.invalid_explicit_members
                    || plan
                        .generic_signature
                        .as_ref()
                        .is_some_and(|s| !s.parameters.is_empty() || !s.constraints.is_empty()))
            {
                continue;
            }
            for (req, sel) in plan.requirements.iter() {
                if req.selector != *selector {
                    continue;
                }
                if let telos_semantic::impls::RequirementSelectionTemplate::ConformanceCallable { callable } = sel {
                    found = Some(callable.clone());
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let cid = found?;
    let method_obj = vm.detached_method_objects.get(&cid).copied()?;
    if is_display {
        vm.display_witness_callables.insert(key, cid);
    } else {
        vm.debug_witness_callables.insert(key, cid);
    }
    Some(method_obj)
}

/// Packs a `StringBuilder` instance into an `any TextWriter` existential carrier
/// using the canonical `TextWriter` trait surface slot layout.
fn pack_string_builder_as_text_writer(vm: &mut VM, sb: Value) -> Value {
    let Some(sb_class_id) = nominal_behavior_class(vm, sb) else {
        return sb;
    };
    let writer_mod_id = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("text").expect("text"),
        telos_modules::ModuleComponent::from_identifier("writer").expect("writer"),
    ]));
    let text_writer_decl = telos_semantic::identity::DeclarationId::new(writer_mod_id, "TextWriter".into());
    let requirement_selectors: Option<Vec<telos_common::selector::Selector>> = vm.typing_registry.semantic_snapshots().find_map(|snapshot| {
        let surface = snapshot.trait_surfaces.get(&text_writer_decl)?;
        Some(surface.iter().map(|(req, _)| req.selector.clone()).collect())
    });
    let Some(selectors) = requirement_selectors else {
        return sb;
    };
    let mut slots = Vec::with_capacity(selectors.len());
    for sel in &selectors {
        let sym = vm.interner.intern(&sel.encode());
        let slot = crate::heap::lookup_method_in_hierarchy(&vm.heap, sb_class_id, sym).map(|method| {
            crate::typing::conformance_environment::RuntimeConformanceSlot::direct(
                method,
                crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            )
        });
        slots.push(slot);
    }
    let view = crate::typing::conformance_environment::RuntimeExistentialView::new(telos_semantic::traits::TraitRef::new(text_writer_decl, Vec::new()), slots);
    let evidence = crate::typing::conformance_environment::RuntimeExistentialEvidence::new(vec![view]);
    let evidence_id = vm.runtime_existential_evidence.intern(evidence);
    let carrier_ref = vm.heap.alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
        underlying: sb,
        evidence: evidence_id,
    })));
    Value::existential(carrier_ref)
}

fn try_display_format(vm: &mut VM, value: Value) -> PhResult<Option<String>> {
    let Some(target_class) = nominal_behavior_class(vm, value) else {
        return Ok(None);
    };
    let format_sel =
        telos_common::selector::Selector::method("format", vec![telos_common::selector::SelectorSlot::Positional]).expect("valid format(_) selector");
    let format_sym = vm.interner.intern(&format_sel.encode());
    let detached_method = lookup_trait_witness_method(vm, target_class, "Display", &format_sel, true);
    let has_class_method = crate::heap::lookup_method_in_hierarchy(&vm.heap, target_class, format_sym).is_some();
    if detached_method.is_none() && !has_class_method {
        return Ok(None);
    }
    let builder_mod_id = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("text").expect("text"),
        telos_modules::ModuleComponent::from_identifier("builder").expect("builder"),
    ]));
    let Some(builder_mod_obj) = vm.module_registry.get(&builder_mod_id).map(|r| r.object) else {
        return Ok(None);
    };
    let sb_sym = vm.interner.intern("StringBuilder");
    let Some(sb_slot) = vm.heap.module(builder_mod_obj).slot_of(sb_sym) else {
        return Ok(None);
    };
    let sb_class = vm.heap.module(builder_mod_obj).globals[sb_slot];
    let call_sym = vm.interner.intern("call()");
    let sb = match vm.send_dynamic(sb_class, call_sym, &[]) {
        Ok(v) => v,
        Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
        Err(_) => return Ok(None),
    };
    let writer = pack_string_builder_as_text_writer(vm, sb);
    let call_res = if let Some(method_obj) = detached_method {
        vm.invoke_method_object(method_obj, value, &[writer])
    } else {
        vm.send_dynamic(value, format_sym, &[writer])
    };
    match call_res {
        Ok(_) => {}
        Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
        Err(_) => return Ok(None),
    }
    let to_str_sym = vm.interner.intern("toString");
    match vm.send_dynamic(sb, to_str_sym, &[]) {
        Ok(s) => Ok(Some(s.to_string(vm))),
        Err(crate::error::VmDriveError::Guest(err)) => Err(err),
        Err(_) => Ok(None),
    }
}

/// Attempts to format `value` through its `Debug::debugFormat(_ formatter: DebugFormatter)`
/// witness or class method using a native VM-backed `DebugFormatterObject`.
pub(crate) fn try_debug_format_doc(
    vm: &mut VM,
    value: Value,
    config: &ExecutablePrettyConfig,
    depth: usize,
    ancestors: &mut [crate::heap::ObjRef],
) -> PhResult<Option<crate::value::pretty::PrettyDoc>> {
    let Some(target_class) = nominal_behavior_class(vm, value) else {
        return Ok(None);
    };
    let debug_sel =
        telos_common::selector::Selector::method("debugFormat", vec![telos_common::selector::SelectorSlot::Positional]).expect("valid debugFormat(_) selector");
    let debug_sym = vm.interner.intern(&debug_sel.encode());
    let detached_method = lookup_trait_witness_method(vm, target_class, "Debug", &debug_sel, false);
    let has_class_method = crate::heap::lookup_method_in_hierarchy(&vm.heap, target_class, debug_sym).is_some();
    if detached_method.is_none() && !has_class_method {
        return Ok(None);
    }
    let fmt_obj = vm.heap.alloc(Object::DebugFormatter(Box::new(crate::heap::DebugFormatterObject::new(
        config.clone(),
        depth,
        config.expand || depth > 0,
        ancestors.to_vec(),
    ))));
    let fmt_val = Value::obj(fmt_obj);
    let state_rc = vm.heap.debug_formatter(fmt_obj).state.clone();
    let call_res = if let Some(method_obj) = detached_method {
        vm.invoke_method_object(method_obj, value, &[fmt_val])
    } else {
        vm.send_dynamic(value, debug_sym, &[fmt_val])
    };
    match call_res {
        Ok(_) => {}
        Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
        Err(_) => return Ok(None),
    }
    let doc = state_rc.borrow_mut().output.take();
    Ok(doc)
}

fn itoa_buf() -> String {
    String::with_capacity(24)
}

/// Formats a `Float` using Telos's `Display` contract: integral finite floats
/// always include `.0` (`1.0`, `0.0`, `-0.0`) so they stay distinct from `Int`.
pub fn format_float_display(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    let s = value.to_string();
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        format!("{s}.0")
    } else {
        s
    }
}

/// Builds a dynamic [`ExecutableIntrinsicSpec`] for an indirect `&family`
/// invocation (`&print`, `&eprint`, `&dbg`, `&pprint`, `&epprint`, `&format`,
/// `&pformat`). Indirect `&dbg` uses [`DebugSiteMetadata::dynamic()`].
pub fn spec_for_dynamic_intrinsic(intrinsic: telos_semantic::console_intrinsic::ConsoleIntrinsicId, arity: usize) -> ExecutableIntrinsicSpec {
    use telos_semantic::console_intrinsic::ConsoleIntrinsicId as Id;
    match intrinsic {
        Id::PrintOne | Id::PrintOptions => ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::Stdout,
            separator: None,
            terminator: None,
            force_flush: None,
            discard_result: false,
            arg_plans: vec![ArgFormatDispatch::DynamicDisplayFallback; arity].into_boxed_slice(),
        },
        Id::EprintOne | Id::EprintOptions => ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::Stderr,
            separator: None,
            terminator: None,
            force_flush: Some(true),
            discard_result: false,
            arg_plans: vec![ArgFormatDispatch::DynamicDisplayFallback; arity].into_boxed_slice(),
        },
        Id::FormatOptions => ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::ReturnString,
            separator: None,
            terminator: Some("".into()),
            force_flush: Some(false),
            discard_result: false,
            arg_plans: vec![ArgFormatDispatch::DynamicDisplayFallback; arity].into_boxed_slice(),
        },
        Id::DbgOne | Id::DbgLabeled | Id::DbgMany => ExecutableIntrinsicSpec::Dbg {
            site: DebugSiteMetadata::dynamic(),
            has_label: intrinsic == Id::DbgLabeled,
            arg_plans: vec![ArgFormatDispatch::DynamicDebugFallback; arity].into_boxed_slice(),
        },
        Id::PprintOptions | Id::PprintConfig | Id::PprintConfigToWriter => ExecutableIntrinsicSpec::Pretty {
            stream: IoStreamTarget::Stdout,
            base_config: ExecutablePrettyConfig::default(),
            arg_plan: ArgFormatDispatch::DynamicDebugFallback,
            discard_result: false,
        },
        Id::EpprintOptions | Id::EpprintConfig => ExecutableIntrinsicSpec::Pretty {
            stream: IoStreamTarget::Stderr,
            base_config: ExecutablePrettyConfig::default(),
            arg_plan: ArgFormatDispatch::DynamicDebugFallback,
            discard_result: false,
        },
        Id::PformatOptions | Id::PformatConfig => ExecutableIntrinsicSpec::Pretty {
            stream: IoStreamTarget::ReturnString,
            base_config: ExecutablePrettyConfig {
                color: ExecutableColorMode::Never,
                ..Default::default()
            },
            arg_plan: ArgFormatDispatch::DynamicDebugFallback,
            discard_result: false,
        },
    }
}

/// Executes `spec` directly against the top `arity` slots of `vm.stack`.
pub fn execute_console_intrinsic(vm: &mut VM, spec: &ExecutableIntrinsicSpec, arity: usize) -> PhResult<()> {
    let base = vm.stack.len() - arity;
    let mut buf = Vec::<u8>::new();

    match spec {
        ExecutableIntrinsicSpec::Print {
            stream,
            separator,
            terminator,
            force_flush,
            discard_result,
            arg_plans,
        } => {
            let sep = separator.as_deref().unwrap_or(" ");
            let term = terminator.as_deref().unwrap_or("\n");
            for i in 0..arity {
                if i > 0 {
                    buf.extend_from_slice(sep.as_bytes());
                }
                let value = vm.stack[base + i];
                let plan = arg_plans.get(i).unwrap_or(&ArgFormatDispatch::DynamicDisplayFallback);
                write_value_with_plan(vm, value, plan, &mut buf)?;
            }
            buf.extend_from_slice(term.as_bytes());

            let should_flush = match (stream, force_flush) {
                (IoStreamTarget::Stderr, _) => true,
                (_, Some(f)) => *f,
                (IoStreamTarget::Stdout, None) => vm.io.stdout.is_tty() && term.contains('\n'),
                _ => false,
            };

            emit_buffer(vm, *stream, &buf, should_flush, base, *discard_result)?;
        }
        ExecutableIntrinsicSpec::PrintFused {
            stream,
            literals,
            holes,
            terminator,
            force_flush,
            discard_result,
        } => {
            let default_hole = (ArgFormatDispatch::DynamicDisplayFallback, FormatSpec::default());
            for i in 0..literals.len() {
                buf.extend_from_slice(literals[i].as_bytes());
                if i < arity {
                    let value = vm.stack[base + i];
                    let (plan, fmt) = holes.get(i).unwrap_or(&default_hole);
                    write_value_with_spec(vm, value, plan, fmt, &mut buf)?;
                }
            }
            buf.extend_from_slice(terminator.as_bytes());
            let should_flush = matches!(stream, IoStreamTarget::Stderr)
                || *force_flush
                || (matches!(stream, IoStreamTarget::Stdout) && vm.io.stdout.is_tty() && terminator.contains('\n'));
            emit_buffer(vm, *stream, &buf, should_flush, base, *discard_result)?;
        }
        ExecutableIntrinsicSpec::FormatInterpolated { literals, holes } => {
            let default_hole = (ArgFormatDispatch::DynamicDisplayFallback, FormatSpec::default());
            for i in 0..literals.len() {
                buf.extend_from_slice(literals[i].as_bytes());
                if i < arity {
                    let value = vm.stack[base + i];
                    let (plan, fmt) = holes.get(i).unwrap_or(&default_hole);
                    write_value_with_spec(vm, value, plan, fmt, &mut buf)?;
                }
            }
            vm.stack.truncate(base);
            let text = String::from_utf8_lossy(&buf).into_owned();
            let val = vm.alloc_string_value(text);
            vm.stack.push(val);
        }
        ExecutableIntrinsicSpec::WriteFused { literals, holes } => {
            let default_hole = (ArgFormatDispatch::DynamicDisplayFallback, FormatSpec::default());
            let hole_count = arity.saturating_sub(1);
            for i in 0..literals.len() {
                buf.extend_from_slice(literals[i].as_bytes());
                if i < hole_count {
                    let value = vm.stack[base + 1 + i];
                    let (plan, fmt) = holes.get(i).unwrap_or(&default_hole);
                    write_value_with_spec(vm, value, plan, fmt, &mut buf)?;
                }
            }
            let writer = vm.stack[base];
            let text = String::from_utf8_lossy(&buf).into_owned();
            let str_val = vm.alloc_string_value(text);
            let write_sym = vm.interner.intern("write(_)");
            let res = match vm.send_dynamic(writer, write_sym, &[str_val]) {
                Ok(v) => v,
                Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
                Err(e) => {
                    return Err(crate::error::RuntimeError::Internal(format!("TextWriter#write failed: {e:?}")).into());
                }
            };
            vm.stack.truncate(base);
            vm.stack.push(res);
        }
        ExecutableIntrinsicSpec::Dbg { site, has_label, arg_plans } => {
            if *has_label && arity == 2 {
                // `dbg(value, label: "...")` — leave `stack[base]` (`value`) in place.
                let value = vm.stack[base];
                let label = vm.stack[base + 1].to_string(vm);
                let plan = arg_plans.first().unwrap_or(&ArgFormatDispatch::DynamicDebugFallback);
                write_dbg_header(site, &mut buf);
                buf.extend_from_slice(label.as_bytes());
                buf.extend_from_slice(b": ");
                write_value_with_plan(vm, value, plan, &mut buf)?;
                buf.push(b'\n');
                vm.write_stderr(&buf)?;
                vm.flush_stderr()?;
                vm.stack.truncate(base + 1);
            } else if arity == 1 {
                // 1-arg `dbg(value)` — leave `stack[base]` in place (zero copy).
                let value = vm.stack[base];
                let plan = arg_plans.first().unwrap_or(&ArgFormatDispatch::DynamicDebugFallback);
                write_dbg_header(site, &mut buf);
                if let Some(src) = site.expr_sources.first() {
                    buf.extend_from_slice(src.as_bytes());
                    buf.extend_from_slice(b" = ");
                }
                write_value_with_plan(vm, value, plan, &mut buf)?;
                buf.push(b'\n');
                vm.write_stderr(&buf)?;
                vm.flush_stderr()?;
            } else {
                // Multi-arg `dbg(a, b, ...)` — emit one line per arg, return Tuple.
                for i in 0..arity {
                    let value = vm.stack[base + i];
                    let plan = arg_plans.get(i).unwrap_or(&ArgFormatDispatch::DynamicDebugFallback);
                    write_dbg_header(site, &mut buf);
                    if let Some(src) = site.expr_sources.get(i) {
                        buf.extend_from_slice(src.as_bytes());
                        buf.extend_from_slice(b" = ");
                    }
                    write_value_with_plan(vm, value, plan, &mut buf)?;
                    buf.push(b'\n');
                }
                vm.write_stderr(&buf)?;
                vm.flush_stderr()?;
                let values: Vec<Value> = vm.stack[base..].to_vec();
                vm.stack.truncate(base);
                let tuple = crate::product::finish_tuple_with_exact_type(vm, values, Vec::new(), None)
                    .map_err(|_| crate::error::PhError::StrError("dbg tuple build failed"))?;
                vm.stack.push(tuple);
            }
        }
        ExecutableIntrinsicSpec::Pretty {
            stream,
            base_config,
            arg_plan,
            discard_result,
        } => {
            let value = vm.stack[base];
            let (sink_is_tty, term_width) = match stream {
                IoStreamTarget::Stdout => (vm.io.stdout.is_tty(), vm.io.stdout.terminal_width()),
                IoStreamTarget::Stderr => (vm.io.stderr.is_tty(), vm.io.stderr.terminal_width()),
                IoStreamTarget::StackWriter | IoStreamTarget::ReturnString => (false, None),
            };
            let mut effective_config = base_config.clone();
            if effective_config.width.is_none()
                && let Some(w) = term_width
            {
                effective_config.width = Some(w as u32);
            }
            let rendered = crate::value::pretty::format_value_pretty_with_dispatch(vm, value, &effective_config, sink_is_tty, term_width)?;
            let _ = arg_plan;
            buf.extend_from_slice(rendered.as_bytes());
            if matches!(stream, IoStreamTarget::Stdout | IoStreamTarget::Stderr) {
                buf.push(b'\n');
            }
            let should_flush = matches!(stream, IoStreamTarget::Stderr) || (matches!(stream, IoStreamTarget::Stdout) && vm.io.stdout.is_tty());
            emit_buffer(vm, *stream, &buf, should_flush, base, *discard_result)?;
        }
    }

    Ok(())
}

/// Executes `spec` consuming a completed `ArgumentPackBuilder` on top of `vm.stack`.
pub fn execute_console_intrinsic_pack(vm: &mut VM, spec: &ExecutableIntrinsicSpec) -> PhResult<()> {
    let builder = vm.pop()?;
    let Some(id) = builder.as_obj() else {
        return Err(crate::error::RuntimeError::Internal("console intrinsic pack builder is not an object".into()).into());
    };
    let builder_kind = vm.heap.pack_builder(id).kind();
    let completed = vm
        .heap
        .pack_builder_mut(id)
        .complete()
        .map_err(|error| vm.pack_builder_error(builder_kind, error))?;
    let mut effective_spec = spec.clone();
    let mut writer_target: Option<Value> = None;
    let pos_len = completed.positionals.len();
    for (&label_sym, &value) in completed.labels.iter().zip(completed.labeled_values.iter()) {
        let key = vm.interner.lookup(label_sym);
        match &mut effective_spec {
            ExecutableIntrinsicSpec::Print {
                stream,
                separator,
                terminator,
                force_flush,
                ..
            } => match key {
                "separator" => {
                    *separator = Some(value.to_string(vm).into_boxed_str());
                }
                "terminator" => {
                    *terminator = Some(value.to_string(vm).into_boxed_str());
                }
                "flush" => {
                    if let Some(b) = value.as_bool() {
                        *force_flush = Some(b);
                    } else {
                        return Err(crate::error::PhError::StrError("flush option must be a Bool"));
                    }
                }
                "to" => {
                    *stream = IoStreamTarget::StackWriter;
                    writer_target = Some(value);
                }
                _ => {
                    return Err(crate::error::PhError::StrError("unknown print option"));
                }
            },
            ExecutableIntrinsicSpec::Pretty { stream, base_config, .. } => match key {
                "indent" => {
                    let n = value.as_int().ok_or(crate::error::PhError::StrError("indent option must be an Int"))?;
                    if n < 0 {
                        return Err(crate::error::PhError::StrError("indent must be >= 0"));
                    }
                    base_config.indent = n as u32;
                }
                "width" => {
                    let n = value.as_int().ok_or(crate::error::PhError::StrError("width option must be an Int"))?;
                    if n < 1 {
                        return Err(crate::error::PhError::StrError("width must be >= 1"));
                    }
                    base_config.width = Some(n as u32);
                }
                "depth" => {
                    let n = value.as_int().ok_or(crate::error::PhError::StrError("depth option must be an Int"))?;
                    if n < 0 {
                        return Err(crate::error::PhError::StrError("depth must be >= 0"));
                    }
                    base_config.depth = Some(n as u32);
                }
                "compact" => {
                    base_config.compact = value.as_bool().ok_or(crate::error::PhError::StrError("compact option must be a Bool"))?;
                }
                "expand" => {
                    base_config.expand = value.as_bool().ok_or(crate::error::PhError::StrError("expand option must be a Bool"))?;
                }
                "sortKeys" => {
                    base_config.sort_keys = value.as_bool().ok_or(crate::error::PhError::StrError("sortKeys option must be a Bool"))?;
                }
                "maxItems" => {
                    let n = value.as_int().ok_or(crate::error::PhError::StrError("maxItems option must be an Int"))?;
                    if n < 0 {
                        return Err(crate::error::PhError::StrError("maxItems must be >= 0"));
                    }
                    base_config.max_items = Some(n as u32);
                }
                "maxStringLength" => {
                    let n = value.as_int().ok_or(crate::error::PhError::StrError("maxStringLength option must be an Int"))?;
                    if n < 0 {
                        return Err(crate::error::PhError::StrError("maxStringLength must be >= 0"));
                    }
                    base_config.max_string_length = Some(n as u32);
                }
                "color" => {
                    base_config.color = decode_color_mode(vm, value)?;
                }
                "to" => {
                    *stream = IoStreamTarget::StackWriter;
                    writer_target = Some(value);
                }
                "options" => {
                    *base_config = decode_pretty_options(vm, value)?;
                }
                _ => {
                    return Err(crate::error::PhError::StrError("unknown pretty option"));
                }
            },
            _ => {}
        }
    }
    if let Some(writer) = writer_target {
        vm.stack.push(writer);
    }
    for v in completed.positionals {
        vm.stack.push(v);
    }
    let res = execute_console_intrinsic(vm, &effective_spec, pos_len);
    if writer_target.is_some() {
        let top = vm.stack.pop();
        let _ = vm.stack.pop();
        if let Some(v) = top {
            vm.stack.push(v);
        }
    }
    res
}

fn decode_option_u32(vm: &VM, value: Value, min: i64, err_type: &'static str, err_min: &'static str) -> PhResult<Option<u32>> {
    if value.is_none() {
        return Ok(None);
    }
    if let Some(obj) = value.as_obj()
        && let Object::OptionSome(opt) = vm.heap.get(obj)
    {
        let n = opt.payload.as_int().ok_or(crate::error::PhError::StrError(err_type))?;
        if n < min {
            return Err(crate::error::PhError::StrError(err_min));
        }
        return Ok(Some(n as u32));
    }
    Err(crate::error::PhError::StrError(err_type))
}

fn decode_pretty_options(vm: &VM, value: Value) -> PhResult<ExecutablePrettyConfig> {
    let Some(obj) = value.as_obj() else {
        return Err(crate::error::PhError::StrError("options must be a PrettyOptions"));
    };
    let Object::Data(data) = vm.heap.get(obj) else {
        return Err(crate::error::PhError::StrError("options must be a PrettyOptions"));
    };
    let descriptor = vm
        .data_registry
        .descriptor(data.descriptor)
        .ok_or(crate::error::PhError::StrError("PrettyOptions descriptor unavailable"))?;
    let layout = vm
        .heap
        .product_layouts
        .get(descriptor.layout)
        .ok_or(crate::error::PhError::StrError("PrettyOptions layout unavailable"))?;
    let load = |idx: u32| -> PhResult<Value> {
        let slot = descriptor
            .component_slots
            .as_ref()
            .and_then(|slots| slots.get(idx as usize).copied())
            .unwrap_or(idx);
        data.storage
            .load_component(layout, slot)
            .map_err(|_| crate::error::PhError::StrError("PrettyOptions field load failed"))
    };
    let indent = load(0)?.as_int().ok_or(crate::error::PhError::StrError("indent option must be an Int"))?;
    if indent < 0 {
        return Err(crate::error::PhError::StrError("indent must be >= 0"));
    }
    let width = decode_option_u32(vm, load(1)?, 1, "width option must be an Int", "width must be >= 1")?;
    let depth = decode_option_u32(vm, load(2)?, 0, "depth option must be an Int", "depth must be >= 0")?;
    let compact = load(3)?.as_bool().ok_or(crate::error::PhError::StrError("compact option must be a Bool"))?;
    let expand = load(4)?.as_bool().ok_or(crate::error::PhError::StrError("expand option must be a Bool"))?;
    let sort_keys = load(5)?.as_bool().ok_or(crate::error::PhError::StrError("sortKeys option must be a Bool"))?;
    let max_items = decode_option_u32(vm, load(6)?, 0, "maxItems option must be an Int", "maxItems must be >= 0")?;
    let max_string_length = decode_option_u32(vm, load(7)?, 0, "maxStringLength option must be an Int", "maxStringLength must be >= 0")?;
    let color = decode_color_mode(vm, load(8)?)?;
    Ok(ExecutablePrettyConfig {
        indent: indent as u32,
        width,
        depth,
        compact,
        expand,
        sort_keys,
        max_items,
        max_string_length,
        color,
    })
}

fn decode_color_mode(vm: &VM, value: Value) -> PhResult<ExecutableColorMode> {
    if let Some(rid) = value.as_adt_singleton()
        && let Some(desc) = vm.adt_registry.variant_descriptor(rid)
    {
        return match desc.semantic_id.selector.encode().as_str() {
            "Auto" => Ok(ExecutableColorMode::Auto),
            "Always" => Ok(ExecutableColorMode::Always),
            "Never" => Ok(ExecutableColorMode::Never),
            _ => Err(crate::error::PhError::StrError("color option must be a ColorMode")),
        };
    }
    Err(crate::error::PhError::StrError("color option must be a ColorMode"))
}

fn write_dbg_header(site: &DebugSiteMetadata, buf: &mut Vec<u8>) {
    if site.line > 0 {
        let _ = write!(buf, "[{}:{}:{}] ", site.file, site.line, site.column);
    } else {
        let _ = write!(buf, "[{}] ", site.file);
    }
}

fn emit_buffer(vm: &mut VM, stream: IoStreamTarget, buf: &[u8], should_flush: bool, base: usize, discard_result: bool) -> PhResult<()> {
    match stream {
        IoStreamTarget::Stdout => {
            vm.write_output(buf)?;
            if should_flush {
                vm.flush_output()?;
            }
            vm.stack.truncate(base);
            if !discard_result {
                let unit = vm.unit_value();
                vm.stack.push(unit);
            }
        }
        IoStreamTarget::Stderr => {
            vm.write_stderr(buf)?;
            if should_flush {
                vm.flush_stderr()?;
            }
            vm.stack.truncate(base);
            if !discard_result {
                let unit = vm.unit_value();
                vm.stack.push(unit);
            }
        }
        IoStreamTarget::ReturnString => {
            vm.stack.truncate(base);
            let text = String::from_utf8_lossy(buf).into_owned();
            let val = vm.alloc_string_value(text);
            vm.stack.push(val);
        }
        IoStreamTarget::StackWriter => {
            let writer = (base > 0).then(|| vm.stack[base - 1]);
            if let Some(writer) = writer {
                let text = String::from_utf8_lossy(buf).into_owned();
                let str_val = vm.alloc_string_value(text);
                let write_sym = vm.interner.intern("write(_)");
                match vm.send_dynamic(writer, write_sym, &[str_val]) {
                    Ok(_) => {}
                    Err(crate::error::VmDriveError::Guest(err)) => return Err(err),
                    Err(e) => return Err(crate::error::RuntimeError::Internal(format!("TextWriter#write failed: {e:?}")).into()),
                }
            }
            vm.stack.truncate(base);
            if !discard_result {
                let unit = vm.unit_value();
                vm.stack.push(unit);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::BufferedOutput;

    #[test]
    fn print_and_eprint_route_independently_and_keep_stack_rooted() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let stderr_handle = stderr.handle();
        let mut vm = VM::new_kernel_with_io(Box::new(stdout), Box::new(stderr));

        vm.stack.push(Value::int(42));
        let s = vm.alloc_string_value("hello".to_string());
        vm.stack.push(s);

        let print_spec = ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::Stdout,
            separator: Some(" ".into()),
            terminator: Some("\n".into()),
            force_flush: Some(true),
            discard_result: true,
            arg_plans: Box::new([ArgFormatDispatch::FastInt, ArgFormatDispatch::FastString]),
        };
        execute_console_intrinsic(&mut vm, &print_spec, 2).expect("print ok");
        assert!(vm.stack.is_empty());
        assert_eq!(stdout_handle.bytes(), b"42 hello\n");
        assert!(stderr_handle.bytes().is_empty());

        let f = Value::float(3.0);
        vm.stack.push(f);
        let eprint_spec = ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::Stderr,
            separator: None,
            terminator: None,
            force_flush: None,
            discard_result: true,
            arg_plans: Box::new([ArgFormatDispatch::FastFloat]),
        };
        execute_console_intrinsic(&mut vm, &eprint_spec, 1).expect("eprint ok");
        assert_eq!(stderr_handle.bytes(), b"3.0\n");
    }

    #[test]
    fn dbg_one_and_labeled_leave_value_in_place() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let stderr_handle = stderr.handle();
        let mut vm = VM::new_kernel_with_io(Box::new(stdout), Box::new(stderr));

        vm.stack.push(Value::int(99));
        let dbg_one = ExecutableIntrinsicSpec::Dbg {
            site: DebugSiteMetadata {
                file: "app.telos".into(),
                line: 7,
                column: 5,
                expr_sources: Box::new(["x + 1".into()]),
            },
            has_label: false,
            arg_plans: Box::new([ArgFormatDispatch::FastInt]),
        };
        execute_console_intrinsic(&mut vm, &dbg_one, 1).expect("dbg ok");
        assert_eq!(vm.stack.len(), 1);
        assert_eq!(vm.stack[0].as_int(), Some(99));
        assert!(stdout_handle.bytes().is_empty());
        assert_eq!(stderr_handle.bytes(), b"[app.telos:7:5] x + 1 = 99\n");

        let label = vm.alloc_string_value("answer".to_string());
        vm.stack.push(label);
        let dbg_labeled = ExecutableIntrinsicSpec::Dbg {
            site: DebugSiteMetadata {
                file: "app.telos".into(),
                line: 8,
                column: 5,
                expr_sources: Box::new([]),
            },
            has_label: true,
            arg_plans: Box::new([ArgFormatDispatch::FastInt]),
        };
        execute_console_intrinsic(&mut vm, &dbg_labeled, 2).expect("dbg labeled ok");
        assert_eq!(vm.stack.len(), 1);
        assert_eq!(vm.stack[0].as_int(), Some(99));
        assert_eq!(
            String::from_utf8(stderr_handle.bytes()).unwrap(),
            "[app.telos:7:5] x + 1 = 99\n[app.telos:8:5] answer: 99\n"
        );
    }

    #[test]
    fn fused_interpolation_formats_without_intermediate_string() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let mut vm = VM::new_kernel_with_io(Box::new(stdout), Box::new(stderr));

        vm.stack.push(Value::int(7));
        vm.stack.push(Value::bool(true));
        let fused = ExecutableIntrinsicSpec::PrintFused {
            stream: IoStreamTarget::Stdout,
            literals: Box::new(["count=".into(), " ok=".into(), "!".into()]),
            holes: Box::new([
                (ArgFormatDispatch::FastInt, FormatSpec::default()),
                (ArgFormatDispatch::FastBool, FormatSpec::default()),
            ]),
            terminator: "\n".into(),
            force_flush: true,
            discard_result: true,
        };
        execute_console_intrinsic(&mut vm, &fused, 2).expect("fused print ok");
        assert_eq!(stdout_handle.bytes(), b"count=7 ok=true!\n");
    }

    #[test]
    fn format_spec_applies_radix_zero_pad_precision_align_and_ieee_edges() {
        let mut vm = VM::new_kernel();
        let cases: Vec<(Value, ArgFormatDispatch, &str, &str)> = vec![
            (Value::int(255), ArgFormatDispatch::FastInt, "#06x", "0x00ff"),
            (Value::int(-7), ArgFormatDispatch::FastInt, "04", "-007"),
            (Value::int(7), ArgFormatDispatch::FastInt, "0>4", "0007"),
            (Value::int(42), ArgFormatDispatch::FastInt, "+05", "+0042"),
            (Value::int(10), ArgFormatDispatch::FastInt, "#b", "0b1010"),
            (Value::int(8), ArgFormatDispatch::FastInt, "#o", "0o10"),
            (Value::int(255), ArgFormatDispatch::FastInt, "X", "FF"),
            (Value::float(-0.0), ArgFormatDispatch::FastFloat, ".2", "-0.00"),
            #[allow(clippy::approx_constant)]
            (Value::float(3.14159), ArgFormatDispatch::FastFloat, ".2", "3.14"),
            (Value::float(f64::NAN), ArgFormatDispatch::FastFloat, "05", "  NaN"),
            (Value::float(f64::INFINITY), ArgFormatDispatch::FastFloat, "+011", "  +Infinity"),
            (Value::float(f64::NEG_INFINITY), ArgFormatDispatch::FastFloat, "011", "  -Infinity"),
            (vm.alloc_string_value("a".to_string()), ArgFormatDispatch::FastString, "^4", " a  "),
            (vm.alloc_string_value("hello".to_string()), ArgFormatDispatch::FastString, ".3", "hel"),
        ];
        for (val, plan, raw_spec, expected) in cases {
            let spec = FormatSpec::parse(raw_spec).expect("valid format spec");
            let mut out = Vec::new();
            write_value_with_spec(&mut vm, val, &plan, &spec, &mut out).expect("format ok");
            assert_eq!(String::from_utf8(out).unwrap(), expected, "spec :{raw_spec}");
        }
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn float_display_preserves_decimal_point_and_special_values() {
        assert_eq!(format_float_display(1.0), "1.0");
        assert_eq!(format_float_display(0.0), "0.0");
        assert_eq!(format_float_display(-0.0), "-0.0");
        assert_eq!(format_float_display(3.14), "3.14");
        assert_eq!(format_float_display(f64::NAN), "NaN");
        assert_eq!(format_float_display(f64::INFINITY), "Infinity");
        assert_eq!(format_float_display(f64::NEG_INFINITY), "-Infinity");
    }

    #[test]
    fn execute_console_intrinsic_pack_applies_separator_and_terminator() {
        let stdout = BufferedOutput::new();
        let stdout_handle = stdout.handle();
        let stderr = BufferedOutput::new();
        let mut vm = VM::new_kernel_with_io(Box::new(stdout), Box::new(stderr));

        let sep_sym = vm.interner.intern("separator");
        let term_sym = vm.interner.intern("terminator");
        let sep_val = vm.alloc_string_value("-".to_string());
        let term_val = vm.alloc_string_value("!\n".to_string());

        let mut builder = crate::heap::ArgumentPackBuilderObject::new();
        builder.push_positional(Value::int(1));
        builder.push_positional(Value::int(2));
        builder.push_positional(Value::int(3));
        builder.append_labeled(sep_sym, sep_val).unwrap();
        builder.append_labeled(term_sym, term_val).unwrap();
        let id = vm.heap.alloc(Object::PackBuilder(Box::new(builder)));
        vm.stack.push(Value::obj(id));

        let spec = ExecutableIntrinsicSpec::Print {
            stream: IoStreamTarget::Stdout,
            separator: None,
            terminator: None,
            force_flush: Some(true),
            discard_result: false,
            arg_plans: Box::new([ArgFormatDispatch::FastInt, ArgFormatDispatch::FastInt, ArgFormatDispatch::FastInt]),
        };
        execute_console_intrinsic_pack(&mut vm, &spec).expect("pack print ok");
        assert_eq!(stdout_handle.bytes(), b"1-2-3!\n");
    }
}
