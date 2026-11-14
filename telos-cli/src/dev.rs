//! `telos dev`: unstable developer commands over loose source.
//!
//! These commands compile the Universe from source and then run, check,
//! tokenize, parse, or disassemble one module, package, project, or inline
//! snippet. They are the development interpreter behind the language corpus,
//! the benchmarks, and editor "run file" actions. They sit outside the
//! resolved-authority command family of `telos-cli.md`, and their surface may
//! change without notice.
//!
//! Exit statuses follow `sysexits.h`, as the interpreter always has: `64`
//! usage, `65` source rejected, `66` missing input, `70` runtime failure, and
//! `74` I/O failure. Any other error prints `Error: …` and exits `1`.

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand, ValueEnum, ValueHint};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use telos_core::compiler::attributes::CompileMode;
use telos_core::diagnostics::style::RenderConfig;
use telos_core::diagnostics::toolchain::DiagnosticFormat;
use telos_core::modules::compile::{EntrySelection, ProgramAnalyzer, ProgramCompileError, ProgramCompiler};
use telos_core::vm::VM;
use telos_modules::identity::ModuleId;
use telos_modules::source::ParsedModuleUnit;
use telos_semantic::DiagnosticDetail;

/// `EX_USAGE`: the request named no input.
const EXIT_USAGE: u8 = 64;
/// `EX_DATAERR`: the source failed to parse, check, or compile.
const EXIT_SOURCE: u8 = 65;
/// `EX_NOINPUT`: the named source does not exist.
const EXIT_NO_INPUT: u8 = 66;
/// `EX_SOFTWARE`: the program failed at runtime or leaked a strict resource.
const EXIT_RUNTIME: u8 = 70;
/// `EX_IOERR`: the program or the driver failed to read or write.
const EXIT_IO: u8 = 74;

/// Arguments of `telos dev`.
#[derive(Debug, Args)]
pub struct DevArgs {
    /// The developer command to run.
    #[command(subcommand)]
    pub command: DevCommand,
}

/// The developer commands.
#[derive(Debug, Subcommand)]
pub enum DevCommand {
    /// Compile the Universe from source, then compile and run a module,
    /// package, project, or inline source.
    Run(RunArgs),
    /// Semantically check a module, package, project, or inline source without
    /// running it. `--diagnostic-format json` prints one JSON object per line.
    Check(SourceArgs),
    /// Print the tokens of a source.
    Tokenize(SourceArgs),
    /// Print the parsed syntax tree of a source.
    Parse(SourceArgs),
    /// Print the disassembled bytecode of a source.
    Disasm(SourceArgs),
}

/// A source path or inline source text; exactly one is required.
#[derive(Debug, Args)]
pub struct SourceArgs {
    /// Path to a `.telos` module, or to a package or project directory.
    #[arg(value_name = "PATH", value_hint = ValueHint::AnyPath, required_unless_present = "source", conflicts_with = "source")]
    pub path: Option<PathBuf>,
    /// Source text to use instead of a file.
    #[arg(short, long, value_name = "SOURCE")]
    pub source: Option<String>,
}

impl SourceArgs {
    /// Returns the inline source or the named file's text.
    fn text(&self) -> Result<String> {
        match (&self.path, &self.source) {
            (_, Some(source)) => Ok(source.clone()),
            (Some(path), None) => fs::read_to_string(path).with_context(|| format!("Failed to read file {}", path.display())),
            (None, None) => bail!("Must provide either a path or --source/-s"),
        }
    }
}

/// Arguments of `telos dev run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// The program to run.
    #[command(flatten)]
    pub input: SourceArgs,
    /// Compile contracts in release mode (U-ANNOT-CONTRACTS plan §3.6):
    /// `@requires` guards stay woven, `@ensures`/`@invariant` guards are
    /// stripped, and reflectable contract metadata is retained unless
    /// `--strip-contract-metadata` is also passed.
    #[arg(long, conflicts_with = "unchecked")]
    pub release: bool,
    /// Compile contracts in unchecked mode (plan §3.6): every contract guard
    /// and, by default, reflectable contract metadata are stripped.
    #[arg(long)]
    pub unchecked: bool,
    /// Strip reflectable contract metadata even under `--release`. Debug mode
    /// always retains it and `--unchecked` already strips it.
    #[arg(long)]
    pub strip_contract_metadata: bool,
    /// Show core library frames in tracebacks.
    #[arg(long)]
    pub trace_core: bool,
    /// Traceback format.
    #[arg(long, value_enum, default_value_t = TraceFormat::Text)]
    pub trace_format: TraceFormat,
    /// Comma-separated trace targets, for example `fibers` or `dispatch`.
    #[arg(long, value_delimiter = ',', value_name = "TARGETS")]
    pub trace: Vec<String>,
}

impl RunArgs {
    /// The contract compile mode selected by `--release` or `--unchecked`.
    fn compile_mode(&self) -> CompileMode {
        if self.unchecked {
            CompileMode::Unchecked
        } else if self.release {
            CompileMode::Release
        } else {
            CompileMode::Debug
        }
    }

    /// Whether `target` was requested with `--trace`.
    fn traces(&self, target: &str) -> bool {
        self.trace.iter().any(|requested| requested == target)
    }
}

/// Rendering of runtime tracebacks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum TraceFormat {
    /// Human-readable frames.
    #[default]
    Text,
    /// One JSON object per traceback.
    Json,
}

/// Runs one `telos dev` command and returns its process status.
pub fn dev(args: DevArgs, config: RenderConfig, detail: DiagnosticDetail, format: DiagnosticFormat) -> u8 {
    // Runtime tracebacks render through the process-wide configuration.
    telos_core::diagnostics::install_render_config(config);
    let result = match args.command {
        DevCommand::Run(args) => run(&args, &config, detail),
        DevCommand::Check(args) => check(&args, &config, detail, format),
        DevCommand::Tokenize(args) => tokenize(&args),
        DevCommand::Parse(args) => parse(&args),
        DevCommand::Disasm(args) => disasm(&args),
    };

    // Dumped after the command, including on the error path: a program that
    // throws still retired the instructions it retired, and the histogram is a
    // measurement, not a success report. Goes to stderr so the golden corpus and
    // the Wren stdout diff stay byte-exact (`opcode_stats::dump`).
    #[cfg(feature = "opcode-histogram")]
    telos_core::opcode_stats::dump();

    result.unwrap_or_else(|error| {
        eprintln!("Error: {error:?}");
        1
    })
}

fn trace_semantic_bootstrap(message: &str) {
    if std::env::var_os("TELOS_TRACE_SEMANTIC_BOOTSTRAP").is_some() {
        eprintln!("[semantic bootstrap trace] {message}");
    }
}

/// Enables `DEBUG` on exactly the requested targets. A global `DEBUG` level
/// would also enable the compiler's own debug instrumentation, flooding stderr.
fn install_trace_targets(targets: &[String]) {
    use tracing_subscriber::filter::{LevelFilter, Targets};
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    use tracing_subscriber::{Layer, fmt};

    let filter = targets
        .iter()
        .filter(|target| !target.is_empty())
        .fold(Targets::new().with_default(LevelFilter::OFF), |filter, target| {
            filter.with_target(target.as_str(), LevelFilter::DEBUG)
        });
    let stderr = fmt::layer().with_writer(std::io::stderr).with_target(false).with_level(false).with_ansi(false);
    let _ = tracing_subscriber::registry().with(stderr.with_filter(filter)).try_init();
}

fn run(args: &RunArgs, config: &RenderConfig, detail: DiagnosticDetail) -> Result<u8> {
    if args.trace.iter().any(|target| !target.is_empty()) {
        install_trace_targets(&args.trace);
    }
    let selection = match (&args.input.source, &args.input.path) {
        (Some(source), _) => EntrySelection::Inline(source.as_str().into()),
        (None, Some(path)) => {
            if !path.exists() {
                eprintln!("Error: File {} does not exist", path.display());
                return Ok(EXIT_NO_INPUT);
            }
            let canonical = fs::canonicalize(path).with_context(|| format!("Failed to resolve path {}", path.display()))?;
            if !canonical.is_dir() {
                EntrySelection::Module(canonical)
            } else if telos_modules::locate_project(&canonical).is_ok() {
                EntrySelection::Project(canonical)
            } else if canonical.join(telos_modules::layout::PACKAGE_ROOT_FILE).is_file() {
                EntrySelection::Package(canonical)
            } else {
                bail!(
                    "directory '{}' is neither a Project (Archon.toml or a declared development world) nor a Package (.telos)",
                    canonical.display()
                );
            }
        }
        (None, None) => match args.input.text() {
            Ok(source) => EntrySelection::Inline(source.as_str().into()),
            Err(error) => {
                eprintln!("Error: {error}");
                return Ok(EXIT_IO);
            }
        },
    };

    if args.traces("dispatch") && !cfg!(feature = "vm-trace") {
        eprintln!("warning: --trace=dispatch requested but the 'vm-trace' cargo feature is not enabled");
    }

    let compile_mode = args.compile_mode();
    let program = match ProgramCompiler::compile_entry_selection_with_mode(selection, compile_mode) {
        Ok(program) => program,
        Err(error) => {
            // Structured diagnostics are formatted here, at the user-facing boundary; never reparse formatted errors.
            match &error {
                ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { source, error, .. }) => {
                    let source_text = fs::read_to_string(source).unwrap_or_default();
                    let path = source.display().to_string();
                    print_syntax_error(error, &source_text, Some(&path), false, config);
                }
                ProgramCompileError::Parse(parse_error) => {
                    let source_text = args
                        .input
                        .source
                        .clone()
                        .or_else(|| args.input.path.as_ref().and_then(|path| fs::read_to_string(path).ok()))
                        .unwrap_or_default();
                    let path = args
                        .input
                        .path
                        .as_ref()
                        .and_then(|path| fs::canonicalize(path).ok())
                        .map(|path| path.display().to_string());
                    print_syntax_error(parse_error, &source_text, path.as_deref(), false, config);
                }
                ProgramCompileError::Semantic(diagnostics) => match diagnostics.snapshot.as_deref() {
                    Some(snapshot) => {
                        for (_, module_diagnostics) in diagnostics.iter() {
                            for diagnostic in module_diagnostics {
                                print_rich_semantic_text(diagnostic, snapshot, snapshot.sources().as_ref(), detail, config);
                            }
                        }
                    }
                    None => {
                        let sources = BTreeMap::new();
                        for (_, module_diagnostics) in diagnostics.iter() {
                            for diagnostic in module_diagnostics {
                                print_semantic_fallback_text(diagnostic, &sources, config);
                            }
                        }
                    }
                },
                _ => eprintln!("Compile error: {error}"),
            }
            return Ok(EXIT_SOURCE);
        }
    };

    trace_semantic_bootstrap("program compilation complete");
    let mut vm = VM::new();
    trace_semantic_bootstrap("VM construction complete");
    vm.compile_mode = compile_mode;
    vm.strip_contract_metadata = args.strip_contract_metadata;
    vm.trace_core = args.trace_core;
    vm.trace_format_json = args.trace_format == TraceFormat::Json;
    vm.trace_fibers = args.traces("fibers");
    trace_semantic_bootstrap("VM execution started");
    let result = vm.run_compiled(&program);
    trace_semantic_bootstrap("VM execution returned");

    let leaks = vm.resources.leaks();
    if !leaks.is_empty() {
        for (kind, site) in &leaks {
            let site = site.map(|site| format!("{}:{}", site.start, site.end)).unwrap_or_else(|| "unknown".to_string());
            eprintln!("Unclosed resource kind: {kind} opened at {site}");
            if kind.to_string() == "BufferedWriter" {
                eprintln!("Note: pending bytes may be lost for unclosed BufferedWriter");
            }
        }
        if vm.strict_resources {
            return Ok(EXIT_RUNTIME);
        }
    }

    let Err(error) = result else {
        return Ok(0);
    };
    // A materialization compiler error does not retain its module identity.
    // Use source only when the compiled program has one unambiguous module.
    let source_module = if program.modules.len() == 1 { program.modules.values().next() } else { None };
    let source_path = source_module
        .and_then(|module| module.source.as_ref())
        .map(|source| source.display_path.display().to_string());
    let source_text = source_module.and_then(|module| module.source_text.as_deref());
    let error = match error {
        telos_core::error::VmDriveError::Guest(error) => error,
        telos_core::error::VmDriveError::Fatal(fault) => {
            eprintln!("{fault}");
            return Ok(EXIT_RUNTIME);
        }
        telos_core::error::VmDriveError::Resource(termination) => {
            eprintln!("{termination}");
            return Ok(EXIT_RUNTIME);
        }
    };
    Ok(match error {
        telos_core::error::PhError::Compile(error) => {
            let source = source_text.map(|text| telos_core::diagnostics::compiler::DiagnosticSource {
                path: source_path.as_deref(),
                text,
            });
            eprint!("{}", telos_core::diagnostics::compiler::render_compiler_diagnostic(&error, source, config));
            EXIT_SOURCE
        }
        telos_core::error::PhError::Parse(error) => {
            let source = source_text.map(|text| telos_core::diagnostics::syntax::SyntaxDiagnosticSource {
                path: source_path.as_deref(),
                text,
            });
            eprint!("{}", telos_core::diagnostics::syntax::render_syntax_diagnostic(&error, source, config));
            EXIT_SOURCE
        }
        telos_core::error::PhError::Runtime(_) | telos_core::error::PhError::ModuleInitialization(_) => EXIT_RUNTIME,
        telos_core::error::PhError::Io(_) => EXIT_IO,
        _ => 1,
    })
}

/// Lexes, parses, and semantically checks a source without running it.
///
/// Exits `0` with no output when the source is clean and `65` after printing
/// its diagnostics otherwise. JSON diagnostics go to stdout, one per line, for
/// editor tooling that shells out per save; text diagnostics go to stderr.
fn check(args: &SourceArgs, config: &RenderConfig, detail: DiagnosticDetail, format: DiagnosticFormat) -> Result<u8> {
    let json = format == DiagnosticFormat::Json;
    let selection = match (&args.path, &args.source) {
        (Some(path), _) => {
            if !path.exists() {
                eprintln!("Error: File {} does not exist", path.display());
                return Ok(EXIT_NO_INPUT);
            }
            if !path.is_dir() {
                EntrySelection::Module(path.clone())
            } else if telos_modules::locate_project(path).is_ok() {
                EntrySelection::Project(path.clone())
            } else {
                EntrySelection::Package(path.clone())
            }
        }
        (None, Some(source)) => EntrySelection::Inline(Arc::from(source.as_str())),
        (None, None) => {
            eprintln!("Error: Either a path or inline source must be provided to check");
            return Ok(EXIT_USAGE);
        }
    };

    let error = match ProgramAnalyzer::analyze_entry_selection(selection) {
        Ok(analyzed) => {
            if !analyzed.semantic.has_errors() {
                return Ok(0);
            }
            for diagnostic in analyzed.semantic.all_diagnostics() {
                if json {
                    print_rich_semantic_json(diagnostic, &analyzed.semantic, &analyzed.sources, detail);
                } else {
                    print_rich_semantic_text(diagnostic, &analyzed.semantic, &analyzed.sources, detail, config);
                }
            }
            return Ok(EXIT_SOURCE);
        }
        Err(error) => error,
    };
    match error {
        ProgramCompileError::Semantic(diagnostics) => {
            let sources = BTreeMap::new();
            for (_, module_diagnostics) in diagnostics.iter() {
                for diagnostic in module_diagnostics {
                    if json {
                        print_semantic_fallback_json(diagnostic, &sources);
                    } else {
                        print_semantic_fallback_text(diagnostic, &sources, config);
                    }
                }
            }
        }
        ProgramCompileError::ModuleLoad(telos_modules::ModuleLoadError::Parse { source, error, .. }) => {
            let source_text = fs::read_to_string(&source).unwrap_or_default();
            let path = source.display().to_string();
            print_syntax_error(&error, &source_text, Some(&path), json, config);
        }
        ProgramCompileError::Parse(parse_error) => {
            let source_text = match &args.path {
                Some(path) => fs::read_to_string(path).unwrap_or_default(),
                None => args.source.clone().unwrap_or_default(),
            };
            let path = args
                .path
                .as_ref()
                .map(|path| fs::canonicalize(path).unwrap_or_else(|_| path.clone()).display().to_string());
            print_syntax_error(&parse_error, &source_text, path.as_deref(), json, config);
        }
        error => eprintln!("Check error: {error}"),
    }
    Ok(EXIT_SOURCE)
}

fn tokenize(args: &SourceArgs) -> Result<u8> {
    let source = args.text()?;
    for token in telos_ast::lexer::Lexer::new(&source) {
        let token = token.unwrap();
        println!("{token:?}");
    }
    Ok(0)
}

fn parse(args: &SourceArgs) -> Result<u8> {
    let source = args.text()?;
    let program = telos_ast::parse_source(&source, 0)?;
    println!("{program:#?}");
    Ok(0)
}

fn disasm(args: &SourceArgs) -> Result<u8> {
    let source = args.text()?;
    print!("{}", telos_core::disasm::disassemble_source(&source)?);
    Ok(0)
}

type ModuleSources = BTreeMap<ModuleId, Arc<ParsedModuleUnit>>;

fn print_rich_semantic_json(
    diagnostic: &telos_semantic::SemanticDiagnostic,
    snapshot: &telos_semantic::SemanticSnapshot,
    sources: &ModuleSources,
    detail: DiagnosticDetail,
) {
    let sources = telos_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    println!(
        "{}",
        telos_core::diagnostics::semantic::semantic_diagnostic_json(diagnostic, snapshot, &sources, detail)
    );
}

fn print_rich_semantic_text(
    diagnostic: &telos_semantic::SemanticDiagnostic,
    snapshot: &telos_semantic::SemanticSnapshot,
    sources: &ModuleSources,
    detail: DiagnosticDetail,
    config: &RenderConfig,
) {
    let sources = telos_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    eprint!(
        "{}",
        telos_core::diagnostics::semantic::render_semantic_diagnostic(diagnostic, snapshot, &sources, detail, config)
    );
}

fn print_semantic_fallback_json(diagnostic: &telos_semantic::SemanticDiagnostic, sources: &ModuleSources) {
    let sources = telos_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    println!("{}", telos_core::diagnostics::semantic::semantic_diagnostic_fallback_json(diagnostic, &sources));
}

fn print_semantic_fallback_text(diagnostic: &telos_semantic::SemanticDiagnostic, sources: &ModuleSources, config: &RenderConfig) {
    let sources = telos_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    eprint!("{}", telos_core::diagnostics::semantic::render_semantic_fallback(diagnostic, &sources, config));
}

fn print_syntax_error(error: &telos_ast::error::SyntaxError, source: &str, path: Option<&str>, json: bool, config: &RenderConfig) {
    if json {
        println!("{}", telos_core::diagnostics::syntax::syntax_diagnostic_json(error, Some(source), path));
    } else {
        let source = telos_core::diagnostics::syntax::SyntaxDiagnosticSource { path, text: source };
        eprint!("{}", telos_core::diagnostics::syntax::render_syntax_diagnostic(error, Some(source), config));
    }
}
