//! Compiler-owned `CliArguments` AST elaboration (`DRV001`, C7/C10).
//!
//! Consumes validated [`CliDerivationPlan`]s from [`crate::cli_derive_plan`]
//! and elaborates ordinary `impl CliArguments for T` statements once into the
//! semantic workspace AST, plus collision-free synthetic module-alias bindings
//! for the canonical `cli` package root.
//!
//! - Tail-clean nested `match` inside `Decoder<T>(envAware: ...)` supports
//!   arbitrary arity (`N > 8`) with zero non-local `return`s.
//! - Supports delegated sum subcommands (`.renamed(...).map(...)`), nested
//!   subcommands, single-domain `@flatten`, doc-comment help fallback, and all
//!   C10 modifiers (`@env`, `@envDelimiter`, `@alias`, `@hiddenAlias`,
//!   `@deprecated`, `@global`, `@section`, `@possibleValues`, `@valueHint`,
//!   `@version`, `@longHelp`, `@example`, `@required`, defaulted `@argument`).

use crate::cli_derive_plan::{
    CliCommandPlan, CliCommandShapePlan, CliDerivationPlan, CliFieldPlan, CliFieldRole, CliSubcommandKind, CliValueHintPlan, collect_module_identifiers,
    fresh_identifier, quote_telos_string, to_upper_kebab_case,
};
use crate::identity::{DeclarationId, ModuleId};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_modules::linker::{ImportBindingId, LinkedProgram, LinkedReadSpec};
use telos_modules::source::ParsedModuleUnit;

/// Generated impl ranges are disjoint even when several derivations
/// elaborate the same unit before semantic indexing.
pub(crate) fn next_impl_offset(unit: &ParsedModuleUnit) -> usize {
    unit.program
        .statements
        .iter()
        .fold(unit.text.len(), |end, stmt| match stmt {
            telos_ast::ast::Statement::Impl(i) => end.max(i.range.end),
            _ => end,
        })
        .saturating_add(1)
}

/// Synthetic `cli` root module alias injected for a module during elaboration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliDerivationAliasBinding {
    pub local_alias: Box<str>,
    pub cli_root_module: ModuleId,
    pub range: SourceRange,
}

/// Elaborates validated `CliDerivationPlan`s into `sources` and `linked` once before semantic structure sharding.
///
/// Returns per-module synthetic alias bindings so phase evidence and `telos-core`
/// lowering reuse the exact same finalized `LinkedReadSpec::Module(cli_root)` slot
/// with zero re-parsing or re-elaboration.
pub fn elaborate_cli_derivations_into_workspace(
    plans: &BTreeMap<DeclarationId, CliDerivationPlan>,
    sources: &mut BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    linked: &mut Arc<LinkedProgram>,
) -> BTreeMap<ModuleId, CliDerivationAliasBinding> {
    let mut plans_by_module: BTreeMap<ModuleId, Vec<&CliDerivationPlan>> = BTreeMap::new();
    for plan in plans.values() {
        if plan.valid {
            plans_by_module.entry(plan.module.clone()).or_default().push(plan);
        }
    }
    if plans_by_module.is_empty() {
        return BTreeMap::new();
    }

    let mut aliases: BTreeMap<ModuleId, CliDerivationAliasBinding> = BTreeMap::new();

    for (module_id, module_plans) in plans_by_module {
        let Some(unit) = sources.get(&module_id) else {
            continue;
        };
        let cli_root_module = module_plans[0].cli_root_module.clone();
        let first_range = module_plans[0].derivation_range;
        let mut used_ids = collect_module_identifiers(&unit.program);
        let cli_alias = fresh_identifier("telosCli", &mut used_ids);

        let mut generated_stmts = Vec::new();
        let mut synth_offset = next_impl_offset(unit);
        for plan in module_plans {
            let impl_src = render_cli_arguments_impl(plan, &cli_alias, &mut used_ids);
            let parsed = telos_ast::parse(&impl_src, synth_offset);
            synth_offset = synth_offset.saturating_add(impl_src.len()).saturating_add(1);
            if parsed.errors.is_empty() {
                generated_stmts.extend(parsed.program.statements);
            } else {
                debug_assert!(
                    false,
                    "telos-semantic::cli_derive generated invalid Telos:\n{impl_src}\nerrors: {:?}",
                    parsed.errors
                );
            }
        }
        if generated_stmts.is_empty() {
            continue;
        }

        // Append elaborated `impl CliArguments for T` statements to the workspace AST.
        let mut updated_unit = (**unit).clone();
        let prog = Arc::make_mut(&mut updated_unit.program);
        prog.statements.extend(generated_stmts);
        sources.insert(module_id.clone(), Arc::new(updated_unit));

        // Inject synthetic `cli_alias -> LinkedReadSpec::Module(cli_root_module)` into
        // the linked read table only. Generated aliases have no source import site.
        if cli_root_module != module_id {
            inject_synthetic_module_binding(linked, &module_id, &cli_alias, &cli_root_module);
            aliases.insert(
                module_id,
                CliDerivationAliasBinding {
                    local_alias: cli_alias.into_boxed_str(),
                    cli_root_module,
                    range: first_range,
                },
            );
        }
    }

    aliases
}

pub(crate) fn inject_synthetic_module_binding(linked: &mut Arc<LinkedProgram>, module_id: &ModuleId, alias: &str, provider: &ModuleId) {
    let linked_mut = Arc::make_mut(linked);
    if let Some(linked_mod) = linked_mut.modules.get_mut(module_id) {
        let target = LinkedReadSpec::Module(provider.clone());
        let slot = linked_mod
            .linked_reads
            .iter()
            .position(|existing| existing == &target)
            .map(|idx| ImportBindingId(idx as u32))
            .unwrap_or_else(|| {
                let id = ImportBindingId(linked_mod.linked_reads.len() as u32);
                linked_mod.linked_reads.push(target);
                id
            });
        linked_mod.bindings.imports.insert(alias.into(), slot);
        if !linked_mod.runtime_dependencies.contains(provider) {
            linked_mod.runtime_dependencies.push(provider.clone());
        }
    }
}

/// Renders one ordinary `impl <trait_path> for <TypeName>` conformance body
/// from a validated [`CliDerivationPlan`].
pub fn render_cli_arguments_impl(plan: &CliDerivationPlan, cli_alias: &str, used: &mut BTreeSet<String>) -> String {
    let mut out = String::new();
    let ty = &plan.type_name;
    let _ = writeln!(out, "impl {} for {ty} {{", plan.trait_path);
    let _ = writeln!(out, "  Self.cli -> {cli_alias}.Cli<{ty}> {{");
    render_command(&mut out, "    ", ty, &plan.root, cli_alias, used);
    let _ = writeln!(out, "  }}");
    let _ = writeln!(out, "}}");
    out
}

fn render_command(out: &mut String, indent: &str, result_type: &str, cmd: &CliCommandPlan, cli_alias: &str, used: &mut BTreeSet<String>) {
    match &cmd.shape {
        CliCommandShapePlan::Leaf {
            ctor_path,
            is_singleton,
            fields,
        } => {
            render_leaf_command(out, indent, result_type, ctor_path, *is_singleton, cmd, fields, cli_alias, used);
        }
        CliCommandShapePlan::Group { subcommands } => {
            let grp_var = fresh_identifier("cliGrp", used);
            let _ = write!(
                out,
                "{indent}let {grp_var} = {cli_alias}.CliGroupBuilder<{result_type}>({})",
                quote_telos_string(&cmd.name)
            );
            render_group_meta_chain(out, cmd);
            let _ = writeln!(out);
            for (idx, sub) in subcommands.iter().enumerate() {
                let cmd_var = fresh_identifier(&format!("cliCmd{idx}"), used);
                match &sub.kind {
                    CliSubcommandKind::Inline(inner) => {
                        let _ = writeln!(out, "{indent}let {cmd_var} = {{");
                        render_command(out, &format!("{indent}  "), result_type, inner, cli_alias, used);
                        let _ = writeln!(out, "{indent}}}");
                    }
                    CliSubcommandKind::Delegated {
                        target_type_source,
                        ctor_label,
                        ..
                    } => {
                        let v_var = fresh_identifier("cliSub", used);
                        let summary_str = sub.summary.as_deref().unwrap_or("");
                        let ctor_arg = match ctor_label {
                            Some(lbl) => format!("{lbl}: {v_var}"),
                            None => v_var.clone(),
                        };
                        let _ = writeln!(
                            out,
                            "{indent}let {cmd_var} = {target_type_source}.cli.renamed({}, {}).map<{result_type}>(|{v_var}| {{ {result_type}::{}({ctor_arg}) }})",
                            quote_telos_string(&sub.name),
                            quote_telos_string(summary_str),
                            sub.case_name,
                        );
                    }
                }
                let _ = writeln!(out, "{indent}let _ = {grp_var}.command({cmd_var})");
            }
            let _ = writeln!(out, "{indent}{grp_var}.build");
        }
    }
}

fn render_group_meta_chain(out: &mut String, cmd: &CliCommandPlan) {
    if let Some(s) = &cmd.summary
        && !s.is_empty()
    {
        let _ = write!(out, ".about({})", quote_telos_string(s));
    }
    if let Some(l) = &cmd.long_description
        && !l.is_empty()
    {
        let _ = write!(out, ".longAbout({})", quote_telos_string(l));
    }
    if let Some(v) = &cmd.version {
        let _ = write!(out, ".version({})", quote_telos_string(v));
    }
    if cmd.hidden {
        let _ = write!(out, ".hidden");
    }
    for ex in &cmd.examples {
        let _ = write!(out, ".example({})", quote_telos_string(ex));
    }
    for alias in &cmd.aliases {
        if alias.hidden {
            let _ = write!(out, ".hiddenAlias({})", quote_telos_string(&alias.spelling));
        } else {
            let _ = write!(out, ".alias({})", quote_telos_string(&alias.spelling));
        }
    }
    if let Some(dep) = &cmd.deprecation {
        if let Some(rep) = &dep.replacement {
            let _ = write!(
                out,
                ".deprecated({}, replacement: {})",
                quote_telos_string(&dep.message),
                quote_telos_string(rep)
            );
        } else {
            let _ = write!(out, ".deprecated({})", quote_telos_string(&dep.message));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_leaf_command(
    out: &mut String,
    indent: &str,
    result_type: &str,
    ctor_path: &str,
    is_singleton: bool,
    cmd: &CliCommandPlan,
    fields: &[CliFieldPlan],
    cli_alias: &str,
    used: &mut BTreeSet<String>,
) {
    let builder_var = fresh_identifier("cliB", used);
    let _ = write!(out, "{indent}let {builder_var} = ({cli_alias}.CliBuilder)({})", quote_telos_string(&cmd.name));
    render_group_meta_chain(out, cmd);
    let _ = writeln!(out);

    if fields.is_empty() {
        if is_singleton {
            let _ = writeln!(out, "{indent}{builder_var}.buildValue<{result_type}>({ctor_path})");
        } else {
            let _ = writeln!(out, "{indent}{builder_var}.buildValue<{result_type}>({ctor_path}())");
        }
        return;
    }

    let mut field_vars: Vec<(String, bool, bool)> = Vec::with_capacity(fields.len());
    for (idx, field) in fields.iter().enumerate() {
        let fvar = fresh_identifier(&format!("cliF{idx}"), used);
        let key = format!("#{}", field.local_name);
        match &field.role {
            CliFieldRole::Flatten { target_type_source, .. } => {
                let _ = writeln!(out, "{indent}let {fvar} = {builder_var}.flatten({target_type_source}.cli)");
                field_vars.push((fvar, true, false));
            }
            CliFieldRole::Argument | CliFieldRole::Rest => {
                let display_name = field.value_name.clone().unwrap_or_else(|| to_upper_kebab_case(&field.local_name));
                let is_defaulted_arg = matches!(field.role, CliFieldRole::Argument) && !field.value_type.is_option() && field.default_expr.is_some();
                if matches!(field.role, CliFieldRole::Rest) {
                    let elem = field.value_type.scalar_inner().telos_source();
                    let _ = write!(
                        out,
                        "{indent}let {fvar} = {cli_alias}.rest({key}, {}, {cli_alias}.cliValue<{elem}>())",
                        quote_telos_string(&display_name)
                    );
                } else if field.value_type.is_option() || is_defaulted_arg {
                    let elem = field.value_type.scalar_inner().telos_source();
                    let _ = write!(
                        out,
                        "{indent}let {fvar} = {cli_alias}.optionalArgument({key}, {}, {cli_alias}.cliValue<{elem}>())",
                        quote_telos_string(&display_name)
                    );
                } else {
                    let ty = field.value_type.telos_source();
                    let _ = write!(
                        out,
                        "{indent}let {fvar} = {cli_alias}.argument({key}, {}, {cli_alias}.cliValue<{ty}>())",
                        quote_telos_string(&display_name)
                    );
                }
                if let Some(h) = &field.help {
                    let _ = write!(out, ".help({})", quote_telos_string(h));
                }
                if field.hidden {
                    let _ = write!(out, ".hidden");
                }
                if let Some(def_expr) = &field.default_expr {
                    let _ = write!(out, ".defaultDisplay({})", quote_telos_string(&def_expr.display));
                }
                if !field.possible_values.is_empty() {
                    let elems: Vec<String> = field.possible_values.iter().map(|s| quote_telos_string(s)).collect();
                    let _ = write!(out, ".possibleValues([{}])", elems.join(", "));
                }
                if field.value_hint != CliValueHintPlan::None {
                    let _ = write!(out, ".valueHint({cli_alias}.ValueHint::{})", field.value_hint.telos_variant_name());
                }
                if let Some(dep) = &field.deprecation {
                    if let Some(rep) = &dep.replacement {
                        let _ = write!(
                            out,
                            ".deprecated({}, replacement: {})",
                            quote_telos_string(&dep.message),
                            quote_telos_string(rep)
                        );
                    } else {
                        let _ = write!(out, ".deprecated({})", quote_telos_string(&dep.message));
                    }
                }
                let _ = writeln!(out);
                let _ = writeln!(out, "{indent}let _ = {builder_var}.argument({fvar})");
                field_vars.push((fvar, false, is_defaulted_arg));
            }
            CliFieldRole::Flag | CliFieldRole::CountFlag | CliFieldRole::Option => {
                let long_name = field.long.as_deref().unwrap_or(&field.local_name);
                match field.role {
                    CliFieldRole::CountFlag => {
                        let _ = write!(out, "{indent}let {fvar} = {cli_alias}.countFlag({key}, {})", quote_telos_string(long_name));
                    }
                    CliFieldRole::Flag => {
                        let _ = write!(out, "{indent}let {fvar} = {cli_alias}.flag({key}, {})", quote_telos_string(long_name));
                    }
                    CliFieldRole::Option => {
                        if field.value_type.is_list() {
                            let elem = field.value_type.scalar_inner().telos_source();
                            let helper = if field.required_attr { "requiredRepeatedOption" } else { "repeatedOption" };
                            let _ = write!(
                                out,
                                "{indent}let {fvar} = {cli_alias}.{helper}({key}, {}, {cli_alias}.cliValue<{elem}>())",
                                quote_telos_string(long_name)
                            );
                        } else if field.value_type.is_option() {
                            let elem = field.value_type.scalar_inner().telos_source();
                            let _ = write!(
                                out,
                                "{indent}let {fvar} = {cli_alias}.optionalOption({key}, {}, {cli_alias}.cliValue<{elem}>())",
                                quote_telos_string(long_name)
                            );
                        } else if let Some(def_expr) = &field.default_expr {
                            let ty = field.value_type.telos_source();
                            let _ = write!(
                                out,
                                "{indent}let {fvar} = {cli_alias}.defaultOption({key}, {}, {cli_alias}.cliValue<{ty}>(), {})",
                                quote_telos_string(long_name),
                                def_expr.source_expr
                            );
                        } else {
                            let ty = field.value_type.telos_source();
                            let _ = write!(
                                out,
                                "{indent}let {fvar} = {cli_alias}.requiredOption({key}, {}, {cli_alias}.cliValue<{ty}>())",
                                quote_telos_string(long_name)
                            );
                        }
                    }
                    _ => unreachable!(),
                }

                if let Some(short) = field.short {
                    let s = (short as char).to_string();
                    let _ = write!(out, ".short({})", quote_telos_string(&s));
                }
                if let Some(vn) = &field.value_name {
                    let _ = write!(out, ".valueName({})", quote_telos_string(vn));
                }
                if let Some(h) = &field.help {
                    let _ = write!(out, ".help({})", quote_telos_string(h));
                }
                if field.hidden {
                    let _ = write!(out, ".hidden");
                }
                if field.global {
                    let _ = write!(out, ".global");
                }
                if let Some(env_var) = &field.env_var {
                    let _ = write!(out, ".env({})", quote_telos_string(env_var));
                }
                if let Some(delim) = &field.env_delimiter {
                    let _ = write!(out, ".envDelimiter({})", quote_telos_string(delim));
                }
                if let Some(def_expr) = &field.default_expr {
                    let _ = write!(out, ".defaultDisplay({})", quote_telos_string(&def_expr.display));
                }
                if let Some(sec) = &field.section {
                    let _ = write!(out, ".section({})", quote_telos_string(sec));
                }
                if !field.possible_values.is_empty() {
                    let elems: Vec<String> = field.possible_values.iter().map(|s| quote_telos_string(s)).collect();
                    let _ = write!(out, ".possibleValues([{}])", elems.join(", "));
                }
                if field.value_hint != CliValueHintPlan::None {
                    let _ = write!(out, ".valueHint({cli_alias}.ValueHint::{})", field.value_hint.telos_variant_name());
                }
                for alias in &field.aliases {
                    if alias.hidden {
                        let _ = write!(out, ".hiddenAlias({})", quote_telos_string(&alias.spelling));
                    } else {
                        let _ = write!(out, ".alias({})", quote_telos_string(&alias.spelling));
                    }
                }
                if let Some(dep) = &field.deprecation {
                    if let Some(rep) = &dep.replacement {
                        let _ = write!(
                            out,
                            ".deprecated({}, replacement: {})",
                            quote_telos_string(&dep.message),
                            quote_telos_string(rep)
                        );
                    } else {
                        let _ = write!(out, ".deprecated({})", quote_telos_string(&dep.message));
                    }
                }
                let _ = writeln!(out);
                let _ = writeln!(out, "{indent}let _ = {builder_var}.option({fvar})");
                field_vars.push((fvar, false, false));
            }
        }
    }

    // Tail-clean nested `match` inside env-aware `Decoder<result_type>` (arbitrary arity, zero non-local returns).
    let m_var = fresh_identifier("cliM", used);
    let env_var = fresh_identifier("cliEnv", used);
    let err_var = fresh_identifier("cliE", used);
    let mut val_vars = Vec::with_capacity(fields.len());
    for idx in 0..fields.len() {
        val_vars.push(fresh_identifier(&format!("cliV{idx}"), used));
    }

    let _ = writeln!(
        out,
        "{indent}{builder_var}.build({cli_alias}.Decoder<{result_type}>(envAware: |{m_var}, {env_var}| {{"
    );
    for (idx, (fvar, is_flatten, is_defaulted_arg)) in field_vars.iter().enumerate() {
        let decode_call = if *is_flatten {
            format!("{fvar}.runWithEnv({m_var}, env: {env_var})")
        } else {
            format!("{fvar}.decoder.runWithEnv({m_var}, env: {env_var})")
        };
        let _ = writeln!(out, "{indent}  match {decode_call} {{");
        let _ = writeln!(out, "{indent}    Result::Error({err_var}) => Result::Error({err_var})");
        if *is_defaulted_arg {
            let opt_var = fresh_identifier(&format!("cliOpt{idx}"), used);
            let inner_var = fresh_identifier(&format!("cliX{idx}"), used);
            let def_src = fields[idx].default_expr.as_ref().map(|d| d.source_expr.as_str()).unwrap_or("");
            let _ = writeln!(out, "{indent}    Result::Ok({opt_var}) => {{");
            let _ = writeln!(
                out,
                "{indent}      let {} = match {opt_var} {{ Option::Some({inner_var}) => {inner_var}; Option::None => {def_src} }}",
                val_vars[idx]
            );
        } else {
            let _ = write!(out, "{indent}    Result::Ok({}) => ", val_vars[idx]);
            if idx + 1 < fields.len() {
                let _ = writeln!(out, "{{");
            }
        }
    }

    let ctor_args: Vec<String> = fields
        .iter()
        .enumerate()
        .map(|(idx, f)| match &f.ctor_label {
            Some(lbl) => format!("{lbl}: {}", val_vars[idx]),
            None => val_vars[idx].clone(),
        })
        .collect();
    let _ = writeln!(out, "Result::Ok({ctor_path}({}))", ctor_args.join(", "));

    for idx in (0..fields.len()).rev() {
        let (_, _, is_defaulted_arg) = field_vars[idx];
        if is_defaulted_arg || idx + 1 < fields.len() {
            let _ = writeln!(out, "{indent}    }}");
        }
        let _ = writeln!(out, "{indent}  }}");
    }
    let _ = writeln!(out, "{indent}}}))");
}
