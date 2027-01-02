//! Lower trusted segments to ordinary impl syntax. Only AST identifiers,
//! escaped literals and parser-validated format specifiers enter a body.
use super::*;
use crate::cli_derive_plan::{collect_module_identifiers, fresh_identifier, quote_telos_string};
use std::fmt::Write;
use telos_ast::ast::Program;
use telos_common::selector::{SelectorBase, SelectorKind, SelectorSlot};
use telos_modules::source::ParsedModuleUnit;

pub(super) fn aliases(program: &Program, range: SourceRange) -> Vec<RecipeAlias> {
    let mut used = collect_module_identifiers(program);
    [
        ("recipeError", registered_error_trait().declaration.module),
        ("recipeFormat", universe_module(&["text", "format"])),
        ("recipeWriter", universe_module(&["text", "writer"])),
    ]
    .into_iter()
    .map(|(base, provider)| RecipeAlias {
        name: fresh_identifier(base, &mut used),
        provider,
        range,
    })
    .collect()
}

#[derive(Default)]
pub(super) struct Generated {
    pub range: SourceRange,
    mappings: Vec<(SourceRange, SourceRange)>,
}

impl Generated {
    pub fn source_range(&self, r: SourceRange) -> Option<SourceRange> {
        self.mappings
            .iter()
            .find_map(|(generated, authored)| generated.contains(r.start).then_some(*authored))
    }
}

struct Body {
    offset: usize,
    text: String,
    mappings: Vec<(SourceRange, SourceRange)>,
}

impl Body {
    fn pos(&self) -> usize {
        self.offset + self.text.len()
    }

    fn mark(&mut self, start: usize, authored: SourceRange) {
        self.mappings.push((SourceRange { start, end: self.pos() }, authored));
    }

    fn template(&mut self, segments: &[Segment], fields: &[String]) {
        for (i, segment) in segments.iter().enumerate() {
            if i != 0 {
                self.text.push_str(" + ")
            }
            match segment {
                Segment::Literal(s) => self.text.push_str(&quote_telos_string(s)),
                Segment::Field {
                    component,
                    name_range,
                    spec,
                    spec_range,
                    ..
                } => {
                    let start = self.pos();
                    let arg = &fields[component.index()];
                    let suffix = spec.as_ref().map(|s| format!(":{s}")).unwrap_or_default();
                    write!(self.text, "\"\\({arg}{suffix})\"").unwrap();
                    self.mark(start, spec_range.unwrap_or(*name_range));
                }
            }
        }
    }

    fn branch(&mut self, site: &Site, projection: &str, fields: &[String], error: &str) {
        let start = self.pos();
        match projection {
            "cause" => {
                if let Some(cause) = &site.cause {
                    let field = &fields[cause.component.index()];
                    if cause.optional {
                        write!(self.text,"match {field} {{\nOption::None => Option::None\nOption::Some(innerValue) => {{\nlet packedValue: {error}.AnyError = innerValue\nOption::Some(packedValue)\n}}\n}}").unwrap();
                    } else {
                        write!(self.text, "{{\nlet packedValue: {error}.AnyError = {field}\nOption::Some(packedValue)\n}}").unwrap();
                    }
                    self.mark(start, cause.range);
                } else {
                    self.text.push_str("Option::None")
                }
            }
            "format" if site.forward => write!(self.text, "{}.format(recipeOutput)", fields[0]).unwrap(),
            "format" => {
                self.text.push_str("{\n");
                for segment in &site.message {
                    match segment {
                        Segment::Field {
                            component,
                            name_range,
                            spec: None,
                            ..
                        } => {
                            let start = self.pos();
                            writeln!(self.text, "{}.format(recipeOutput)", fields[component.index()]).unwrap();
                            self.mark(start, *name_range);
                        }
                        _ => {
                            self.text.push_str("recipeOutput.write(");
                            self.template(std::slice::from_ref(segment), fields);
                            self.text.push_str(")\n");
                        }
                    }
                }
                self.text.push('}');
            }
            property if site.forward => write!(self.text, "{}.{property}", fields[0]).unwrap(),
            "help" if !site.help.is_empty() => {
                self.text.push_str("Option::Some(");
                self.template(&site.help, fields);
                self.text.push(')');
            }
            "diagnosticCode" if site.code.is_some() => {
                let (code, _) = site.code.as_ref().unwrap();
                write!(self.text, "Option::Some({})", quote_telos_string(code)).unwrap();
            }
            _ => self.text.push_str("Option::None"),
        }
        self.mark(start, site.range);
    }

    fn projection(&mut self, def: &AlgebraicDef, sites: &[Site], projection: &str, error: &str) {
        if let Some(components) = def.components() {
            let fields = components.into_iter().map(|c| format!("self.{}", c.local_name)).collect::<Vec<_>>();
            self.branch(&sites[0], projection, &fields, error);
            return;
        }
        self.text.push_str("match self {\n");
        for site in sites {
            let variant = site.variant.as_ref().expect("checked case");
            let SelectorBase::Named(base) = &variant.selector.base else { unreachable!() };
            write!(self.text, "{}::{base}", def.name).unwrap();
            let mut fields = Vec::new();
            if variant.selector.kind == SelectorKind::Method {
                self.text.push('(');
                for (i, slot) in variant.selector.slots.iter().enumerate() {
                    if i != 0 {
                        self.text.push_str(", ")
                    }
                    if let SelectorSlot::Label(label) = slot {
                        write!(self.text, "{label}: ").unwrap()
                    }
                    let name = format!("recipeValue{i}");
                    self.text.push_str(&name);
                    fields.push(name);
                }
                self.text.push(')');
            }
            self.text.push_str(" => ");
            self.branch(site, projection, &fields, error);
            self.text.push('\n');
        }
        self.text.push('}');
    }
}

pub(super) fn elaborate(unit: &mut ParsedModuleUnit, owner: &DeclarationId, sites: &[Site], aliases: &[RecipeAlias]) -> Result<Generated, SemanticDiagnostic> {
    let offset = crate::cli_derive::next_impl_offset(unit);
    let def = unit
        .program
        .statements
        .iter()
        .find_map(|s| match s {
            Statement::Data(d) if d.name == owner.name.as_ref() => Some(d),
            _ => None,
        })
        .expect("recipe owner");
    let error = &aliases[0].name;
    let format = &aliases[1].name;
    let writer = &aliases[2].name;
    let mut body = Body {
        offset,
        text: String::new(),
        mappings: Vec::new(),
    };
    let mut target = def.name.clone();
    let mut generics = String::new();
    if !def.generic_parameters.is_empty() {
        let params = def.generic_parameters.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
        write!(target, "<{params}>").unwrap();
        let declarations = def
            .generic_parameters
            .iter()
            .map(|p| &unit.text[p.name_range.start..p.range.end])
            .collect::<Vec<_>>()
            .join(", ");
        generics = format!("<{declarations}>");
    }
    if let Some(clause) = &def.where_clause {
        let syntax = &unit.text[clause.range.start..clause.range.end];
        if !syntax.starts_with("where") {
            target.push_str(" where")
        }
        write!(target, " {syntax}").unwrap();
    }
    if sites[0].forward || !sites[0].message.is_empty() {
        writeln!(
            body.text,
            "impl{generics} {format}.Display for {target} {{\nformat(_ recipeOutput: any {writer}.TextWriter) -> Unit {{"
        )
        .unwrap();
        body.projection(def, sites, "format", error);
        body.text.push_str("\n}\n}\n");
    }
    writeln!(body.text, "impl{generics} {error}.Error for {target} {{").unwrap();
    for (name, needed) in [
        ("cause", sites.iter().any(|s| s.cause.is_some())),
        ("help", sites.iter().any(|s| s.forward || !s.help.is_empty())),
        ("diagnosticCode", sites.iter().any(|s| s.forward || s.code.is_some())),
    ] {
        if !needed {
            continue;
        }
        let ty = if name == "cause" { format!("{error}.AnyError") } else { "String".to_owned() };
        writeln!(body.text, "{name} -> Option<{ty}> {{").unwrap();
        body.projection(def, sites, name, error);
        body.text.push_str("\n}\n");
    }
    body.text.push_str("}\n");
    let parsed = telos_ast::parse(&body.text, offset);
    if let Some(e) = parsed.errors.first() {
        return Err(invalid(
            &owner.module,
            sites[0].range,
            format!("could not elaborate error implementation: {:?}", e.kind),
        ));
    }
    Arc::make_mut(&mut unit.program).statements.extend(parsed.program.statements);
    Ok(Generated {
        range: SourceRange {
            start: offset,
            end: body.pos(),
        },
        mappings: body.mappings,
    })
}
