//! `telos doc`: render, and check, Telosdoc documentation.
//!
//! Documentation comes from one of two places. A compiled `.telosc` is read
//! source-free from its `PRESENTATION` section; resolved package sources are
//! captured the same way `telos compile` does, retaining every documented
//! declaration. Either way the result is data first (`DocModel`) and
//! rendered second.

use crate::cli::{DocArgs, DocFormat, DocSource};
use crate::error::CliError;
use crate::input::prepare_documentation;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableDocDirectiveV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1,
    PortableDocumentationRecordV1, PresentationSectionV1,
};
use phalcom_core::modules::{ArtifactPresentationPolicy, PackageDocDiagnostic, load_artifact_presentation};
use phalcom_type_meta::identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableStaticDomainDeclarationRef};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// One rendered documentation entry.
struct Entry {
    kind: &'static str,
    name: String,
    summary: Option<String>,
    body: String,
    directives: Vec<(&'static str, String, String)>,
    examples: Vec<(String, String)>,
}

/// Everything a rendering needs.
struct DocModel {
    source: String,
    retention: DocumentationRetentionV1,
    documented: u32,
    total: u32,
    entries: Vec<Entry>,
    diagnostics: Vec<PackageDocDiagnostic>,
}

fn module_label(module: &StableModuleRef) -> String {
    if module.path.is_empty() {
        "<root>".to_owned()
    } else {
        module.path.iter().map(|part| part.to_string()).collect::<Vec<_>>().join(".")
    }
}

fn declaration_label(declaration: &StableDeclarationRef) -> String {
    let name = declaration.path.iter().map(|part| part.to_string()).collect::<Vec<_>>().join(".");
    if declaration.module.path.is_empty() { name } else { format!("{}.{name}", module_label(&declaration.module)) }
}

fn side_separator(side: StableDispatchSide) -> &'static str {
    match side {
        StableDispatchSide::Instance => "#",
        StableDispatchSide::Class => "::",
    }
}

fn domain_label(domain: &StableStaticDomainDeclarationRef) -> String {
    match domain {
        StableStaticDomainDeclarationRef::Nominal(declaration) => declaration_label(declaration),
        StableStaticDomainDeclarationRef::Associated(associated) => format!("{}.{}", declaration_label(&associated.owner), associated.name),
    }
}

/// The kind and qualified name a portable owner is shown under.
fn owner_label(owner: &PortableDocumentationOwnerV1) -> (&'static str, String) {
    match owner {
        PortableDocumentationOwnerV1::Module(module) => ("module", module_label(module)),
        PortableDocumentationOwnerV1::Declaration(declaration) => ("declaration", declaration_label(declaration)),
        PortableDocumentationOwnerV1::Callable(callable) => {
            let owner = match &callable.owner {
                StableCallableOwnerRef::Declaration(declaration) => declaration_label(declaration),
                StableCallableOwnerRef::Variant(variant) => format!("{}.{}", declaration_label(&variant.owner), variant.selector),
                StableCallableOwnerRef::Conformance(implementation) => format!("{}.impl{}", module_label(&implementation.module), implementation.local_id),
            };
            ("callable", format!("{owner}{}{}", side_separator(callable.side), callable.selector))
        }
        PortableDocumentationOwnerV1::Field(field) => ("field", format!("{}{}{}", declaration_label(&field.owner), side_separator(field.side), field.name)),
        PortableDocumentationOwnerV1::DataComponent(component) => ("component", format!("{}[{}]", declaration_label(&component.owner), component.index)),
        PortableDocumentationOwnerV1::Variant(variant) => ("variant", format!("{}.{}", declaration_label(&variant.owner), variant.selector)),
        PortableDocumentationOwnerV1::VariantField(field) => (
            "variant field",
            format!("{}.{}[{}]", declaration_label(&field.variant.owner), field.variant.selector, field.index),
        ),
        PortableDocumentationOwnerV1::VariantFamily(owner, base) => ("variant family", format!("{}.{base}", declaration_label(owner))),
        PortableDocumentationOwnerV1::StaticDomainDeclaration(domain) => ("static domain", domain_label(domain)),
        PortableDocumentationOwnerV1::StaticCase(domain, selector) => ("static case", format!("{}.{selector}", domain_label(domain))),
        PortableDocumentationOwnerV1::AssociatedType(requirement) => {
            ("associated type", format!("{}.type#{}", declaration_label(&requirement.owner), requirement.index))
        }
        PortableDocumentationOwnerV1::TypeMember(member) => ("type member", format!("{}.{}", declaration_label(&member.owner), member.selector)),
        PortableDocumentationOwnerV1::Binding(module, name) | PortableDocumentationOwnerV1::ModuleBinding(module, name) => {
            ("binding", format!("{}.{name}", module_label(module)))
        }
    }
}

fn reference_label(reference: &PortableDocReferenceV1) -> String {
    match reference {
        PortableDocReferenceV1::LexicalDeclaration { path } => path.to_string(),
        PortableDocReferenceV1::Member { owner, side, selector } => {
            let separator = match side {
                PortableDocMemberSideV1::Instance => "#",
                PortableDocMemberSideV1::Class => "::",
            };
            format!("{}{separator}{selector}", owner.as_deref().unwrap_or(""))
        }
        PortableDocReferenceV1::ExternalUrl { label, url } => format!("{label} <{url}>"),
    }
}

fn entry_of(record: &PortableDocumentationRecordV1) -> Entry {
    let (kind, name) = owner_label(&record.owner);
    let summary = record.summary.as_deref().filter(|summary| !summary.is_empty()).map(str::to_owned);
    // A body that repeats its own summary is shown once.
    let body = record.body_markdown.trim();
    let body = match &summary {
        Some(summary) => body.strip_prefix(summary.as_str()).unwrap_or(body).trim_start().to_owned(),
        None => body.to_owned(),
    };
    let directives = record
        .directives
        .iter()
        .map(|directive| match directive {
            PortableDocDirectiveV1::Param { authored_name, description } => ("param", authored_name.to_string(), description.to_string()),
            PortableDocDirectiveV1::TypeParam { authored_name, description } => ("typeparam", authored_name.to_string(), description.to_string()),
            PortableDocDirectiveV1::Returns { description } => ("returns", String::new(), description.to_string()),
            PortableDocDirectiveV1::Raises { target, description } => ("raises", reference_label(target), description.to_string()),
            PortableDocDirectiveV1::See { targets } => ("see", targets.iter().map(reference_label).collect::<Vec<_>>().join(", "), String::new()),
        })
        .collect();
    let examples = record
        .examples
        .iter()
        .map(|example| (if example.language.is_empty() { "phalcom".to_owned() } else { example.language.to_string() }, example.source.to_string()))
        .collect();
    Entry { kind, name, summary, body, directives, examples }
}

fn model_of(source: String, section: &PresentationSectionV1, diagnostics: Vec<PackageDocDiagnostic>) -> DocModel {
    let mut entries = section.records.iter().map(entry_of).collect::<Vec<_>>();
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(b.kind)));
    DocModel {
        source,
        retention: section.retention,
        documented: section.coverage.documented_symbols,
        total: section.coverage.total_symbols,
        entries,
        diagnostics,
    }
}

fn retention_name(retention: DocumentationRetentionV1) -> &'static str {
    match retention {
        DocumentationRetentionV1::None => "none",
        DocumentationRetentionV1::Public => "public",
        DocumentationRetentionV1::All => "all",
    }
}

fn directive_line(kind: &str, name: &str, text: &str) -> String {
    let mut line = format!("@{kind}");
    if !name.is_empty() {
        let _ = write!(line, " {name}");
    }
    if !text.is_empty() {
        let _ = write!(line, " {text}");
    }
    line
}

fn render_human(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} ({} retention, {}/{} symbols documented)",
        model.source,
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(out, "\n{} [{}]", entry.name, entry.kind);
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "  {summary}");
        }
        for line in entry.body.lines() {
            let _ = writeln!(out, "  {line}");
        }
        for (kind, name, text) in &entry.directives {
            let _ = writeln!(out, "  {}", directive_line(kind, name, text));
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(out, "  example ({language}):");
            for line in source.lines() {
                let _ = writeln!(out, "    {line}");
            }
        }
    }
    render_human_diagnostics(&mut out, &model.diagnostics);
    out
}

fn render_human_diagnostics(out: &mut String, diagnostics: &[PackageDocDiagnostic]) {
    for diagnostic in diagnostics {
        let _ = writeln!(
            out,
            "{}: {}:{}:{}: {} [{}]",
            diagnostic.severity, diagnostic.module, diagnostic.line, diagnostic.column, diagnostic.message, diagnostic.code
        );
    }
}

fn render_markdown(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {}\n", model.source);
    let _ = writeln!(
        out,
        "Retention: `{}`. Coverage: {}/{} symbols documented.\n",
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(out, "## `{}`\n\n*{}*\n", entry.name, entry.kind);
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "{summary}\n");
        }
        if !entry.body.is_empty() {
            let _ = writeln!(out, "{}\n", entry.body);
        }
        for (kind, name, text) in &entry.directives {
            let _ = writeln!(out, "- **@{kind}**{}{}", if name.is_empty() { String::new() } else { format!(" `{name}`") }, if text.is_empty() { String::new() } else { format!(" {text}") });
        }
        if !entry.directives.is_empty() {
            out.push('\n');
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(out, "```{language}\n{source}\n```\n");
        }
    }
    if !model.diagnostics.is_empty() {
        let _ = writeln!(out, "## Diagnostics\n");
        for diagnostic in &model.diagnostics {
            let _ = writeln!(
                out,
                "- {} `{}:{}:{}` {} (`{}`)",
                diagnostic.severity, diagnostic.module, diagnostic.line, diagnostic.column, diagnostic.message, diagnostic.code
            );
        }
    }
    out
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn render_html(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n</head>\n<body>", escape_html(&model.source));
    let _ = writeln!(out, "<h1>{}</h1>", escape_html(&model.source));
    let _ = writeln!(
        out,
        "<p>Retention: <code>{}</code>. Coverage: {}/{} symbols documented.</p>",
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(out, "<section>\n<h2><code>{}</code> <small>{}</small></h2>", escape_html(&entry.name), entry.kind);
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "<p>{}</p>", escape_html(summary));
        }
        if !entry.body.is_empty() {
            let _ = writeln!(out, "<pre>{}</pre>", escape_html(&entry.body));
        }
        if !entry.directives.is_empty() {
            out.push_str("<ul>\n");
            for (kind, name, text) in &entry.directives {
                let _ = writeln!(out, "<li>{}</li>", escape_html(&directive_line(kind, name, text)));
            }
            out.push_str("</ul>\n");
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(out, "<pre><code class=\"language-{}\">{}</code></pre>", escape_html(language), escape_html(source));
        }
        out.push_str("</section>\n");
    }
    if !model.diagnostics.is_empty() {
        out.push_str("<h2>Diagnostics</h2>\n<ul>\n");
        for diagnostic in &model.diagnostics {
            let _ = writeln!(
                out,
                "<li>{} <code>{}:{}:{}</code> {} (<code>{}</code>)</li>",
                diagnostic.severity,
                escape_html(&diagnostic.module),
                diagnostic.line,
                diagnostic.column,
                escape_html(&diagnostic.message),
                escape_html(&diagnostic.code)
            );
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</body>\n</html>\n");
    out
}

fn render_json(model: &DocModel) -> String {
    let entries = model
        .entries
        .iter()
        .map(|entry| {
            serde_json::json!({
                "name": entry.name,
                "kind": entry.kind,
                "summary": entry.summary,
                "body": entry.body,
                "directives": entry.directives.iter().map(|(kind, name, text)| serde_json::json!({ "kind": kind, "name": name, "text": text })).collect::<Vec<_>>(),
                "examples": entry.examples.iter().map(|(language, source)| serde_json::json!({ "language": language, "source": source })).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>();
    let diagnostics = model
        .diagnostics
        .iter()
        .map(|d| {
            serde_json::json!({
                "module": d.module, "code": d.code, "severity": d.severity, "message": d.message, "line": d.line, "column": d.column,
            })
        })
        .collect::<Vec<_>>();
    let document = serde_json::json!({
        "source": model.source,
        "retention": retention_name(model.retention),
        "coverage": { "documented": model.documented, "total": model.total },
        "entries": entries,
        "diagnostics": diagnostics,
    });
    let mut text = serde_json::to_string_pretty(&document).expect("documentation JSON is serializable");
    text.push('\n');
    text
}

fn extension(format: DocFormat) -> &'static str {
    match format {
        DocFormat::Human => "txt",
        DocFormat::Markdown => "md",
        DocFormat::Json => "json",
        DocFormat::Html => "html",
    }
}

/// Where `--output` sends the rendering: an existing directory or an
/// extension-less path names a directory that receives `documentation.<ext>`;
/// anything else is the file itself.
fn output_file(output: &Path, format: DocFormat) -> PathBuf {
    if output.is_dir() || output.extension().is_none() {
        output.join(format!("documentation.{}", extension(format)))
    } else {
        output.to_path_buf()
    }
}

fn emit(rendered: &str, output: Option<&Path>, format: DocFormat) -> Result<(), CliError> {
    match output {
        None => {
            print!("{rendered}");
            Ok(())
        }
        Some(output) => {
            let file = output_file(output, format);
            if let Some(parent) = file.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(|error| CliError::io(format!("{}: {error}", parent.display())))?;
            }
            std::fs::write(&file, rendered).map_err(|error| CliError::io(format!("{}: {error}", file.display())))?;
            println!("wrote {}", file.display());
            Ok(())
        }
    }
}

/// `telos doc`.
pub fn doc(args: &DocArgs) -> Result<(), CliError> {
    let limits = ValidationLimits::default();
    let model = match &args.source {
        DocSource::Artifact { artifact } => {
            let bytes = std::fs::read(artifact).map_err(|error| CliError::io(format!("{}: {error}", artifact.display())))?;
            let section = load_artifact_presentation(&bytes, ArtifactPresentationPolicy::Documentation, &limits)?
                .ok_or_else(|| CliError::artifact(format!("{} retains no documentation (compile with --documentation public or all)", artifact.display())))?;
            model_of(artifact.display().to_string(), &section, Vec::new())
        }
        DocSource::Source(input) => {
            let documentation = prepare_documentation(input.as_ref())?;
            model_of(format!("{} {}", input.name, input.version), &documentation.section, documentation.diagnostics)
        }
    };

    if args.check {
        // The check reports problems and nothing else; the rendering is only
        // produced when asked for with `--output`.
        let mut report = String::new();
        render_human_diagnostics(&mut report, &model.diagnostics);
        eprint!("{report}");
        if args.output.is_some() {
            emit(&render(&model, args.format), args.output.as_deref(), args.format)?;
        }
        if !model.diagnostics.is_empty() {
            return Err(CliError::documentation(format!("{} documentation diagnostic(s)", model.diagnostics.len())));
        }
        return Ok(());
    }
    emit(&render(&model, args.format), args.output.as_deref(), args.format)
}

fn render(model: &DocModel, format: DocFormat) -> String {
    match format {
        DocFormat::Human => render_human(model),
        DocFormat::Markdown => render_markdown(model),
        DocFormat::Json => render_json(model),
        DocFormat::Html => render_html(model),
    }
}
