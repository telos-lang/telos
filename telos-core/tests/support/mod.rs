#![allow(dead_code, clippy::too_many_arguments)]
//! Shared helpers for the language acceptance corpus (TelosDoc expectations).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(feature = "test-timings")]
use std::time::Instant;

use telos_ast::error::SyntaxError;
use telos_common::range::SourceRange;
use telos_common::source_layout::is_telos_source_file_name;
use telos_core::compiler::lib::{CompilerError, ProductOptimizationMode};
use telos_core::error::{IoError, PhError, VmBootstrapError, VmDriveError};
#[cfg(feature = "test-timings")]
use telos_core::instrumentation::FixtureTiming;
use telos_core::modules::compile::{ProgramCompilationOptions, ProgramCompileError, ProgramSemanticDiagnostics};
use telos_core::modules::compile_session::ProgramCompilationSession;
use telos_core::modules::testing_policy_authority::{AuthenticatedModuleTestPolicy, authenticate_module_test_policy};
use telos_core::vm::expectation_observer::{ExpectationObserver, RegisteredObservationSite, RuntimeExpectationOracle};
use telos_core::vm::{BufferedOutput, VM};
use telos_doc::directive::{DocDirectiveSyntax, ExpectationNamespace};
use telos_doc::{decode_expectation_string_payload, form_doc_blocks, parse_documentation};
use telos_modules::identity::{ModuleId, SourceId};
use telos_modules::session::SourceRevision;
use telos_modules::testing_header::{RecoveredModuleTestPolicyRequest, RequestedPhase, RequestedRegistration};
use telos_modules::{ModulePath, ResolvedProjectId};
use telos_semantic::expectations::{
    AttachedExpectation, ExpectValuePattern, ExpectationOutcomeStatus, ExpectationResult, ExpectationTargetKind, attach_module_expectations,
    evaluate_semantic_expectations, matches_expected_stdout, parse_expect_tolerance, parse_expect_value_pattern, resolve_expected_type_in_isolated_store,
};

/// Compiles the fixture with its checked lowering and without expectation instrumentation.
fn disassemble_fixture(rel_path: &str, path: &Path) -> String {
    use std::collections::HashSet;
    use telos_core::heap::{ObjRef, Object};
    use telos_core::method::MethodKind;
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};

    fn collect(vm: &VM, closure: ObjRef, seen: &mut HashSet<ObjRef>, out: &mut String) {
        if !seen.insert(closure) {
            return;
        }
        let chunk = &vm.heap.closure(closure).callable.chunk;
        out.push_str(&format!("{:?}\n", chunk.code));
        for value in &chunk.constants {
            if let Some(object) = value.as_obj() {
                match vm.heap.get(object) {
                    Object::Closure(_) => collect(vm, object, seen, out),
                    Object::Method(method) => {
                        if let MethodKind::Closure(body) = method.kind {
                            collect(vm, body, seen, out);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let source = fs::read_to_string(path).unwrap_or_else(|error| panic!("read disasm fixture {rel_path}: {error}"));
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Module(path.to_path_buf()))
        .unwrap_or_else(|error| panic!("check disasm fixture {rel_path}: {error}"));
    let mut vm = VM::new();
    vm.materialize_program(&program).expect("materialize disasm fixture");
    let closure = vm
        .compile_program_module_closure(&program.entry, &source, &program)
        .unwrap_or_else(|error| panic!("compile disasm fixture {rel_path}: {error}"));
    let mut out = String::new();
    collect(&vm, closure, &mut HashSet::new(), &mut out);
    out
}

#[derive(Debug)]
enum CorpusOutcome {
    Success,
    ProgramCompileFailure(ProgramCompileError),
    BytecodeParseFailure(SyntaxError),
    BytecodeCompileFailure(CompilerError),
    BootstrapFailure(VmBootstrapError),
    IoFailure(IoError),
    RuntimeFailure(VmDriveError),
}

/// Failure phase expected by a negative corpus lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedFailurePhase {
    /// Accept any structured failure matching the fixture's own `@!phase.*`.
    Any,
    /// Front-end parser failure.
    Parse,
    /// Formal semantic-analysis failure.
    Semantic,
    /// Program or VM bytecode compilation failure.
    Compile,
    /// Runtime-language failure after compilation.
    Runtime,
}

impl ExpectedFailurePhase {
    fn matches(self, outcome: &CorpusOutcome) -> bool {
        match self {
            Self::Any => !matches!(outcome, CorpusOutcome::Success),
            Self::Parse => matches!(
                outcome,
                CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Parse(_)) | CorpusOutcome::BytecodeParseFailure(_)
            ),
            Self::Semantic => matches!(outcome, CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Semantic(_))),
            Self::Compile => {
                matches!(
                    outcome,
                    CorpusOutcome::ProgramCompileFailure(error)
                        if !matches!(error, ProgramCompileError::Parse(_) | ProgramCompileError::Semantic(_))
                ) || matches!(outcome, CorpusOutcome::BytecodeCompileFailure(_))
            }
            Self::Runtime => matches!(outcome, CorpusOutcome::RuntimeFailure(_)),
        }
    }
}

impl std::fmt::Display for ExpectedFailurePhase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Any => "any failure",
            Self::Parse => "parse",
            Self::Semantic => "semantic",
            Self::Compile => "compile",
            Self::Runtime => "runtime",
        };
        f.write_str(name)
    }
}

fn corpus_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/language")
}

fn case_name(path: &Path) -> String {
    path.strip_prefix(corpus_root()).unwrap_or(path).display().to_string()
}

fn authenticate_fixture_header(case_label: &str, path: &Path, source: &str) -> AuthenticatedModuleTestPolicy {
    let module = ModuleId::resolved(ResolvedProjectId::ephemeral(1), ModulePath::root());
    let source_id = SourceId(path.to_string_lossy().into());
    let rev = SourceRevision(1);
    let arc_source: Arc<str> = Arc::from(source);
    let recovered = RecoveredModuleTestPolicyRequest::recover(module.clone(), source_id.clone(), rev, Arc::clone(&arc_source))
        .unwrap_or_else(|err| panic!("[{case_label}] invalid module test header: {} (at {:?})", err.reason, err.range));
    authenticate_module_test_policy(&recovered, &module, &source_id, rev, source, true)
        .unwrap_or_else(|err| panic!("[{case_label}] failed to authenticate test policy: {err}"))
}

#[derive(Debug)]
struct DiagnosticDirective {
    code: String,
    phase: Option<String>,
    message: Option<String>,
}

#[derive(Debug)]
struct ErrorDirective {
    error_type: Option<String>,
    message: String,
}

#[derive(Debug)]
struct StdoutDirective {
    expected: String,
    exact: bool,
}

fn extract_raw_directives(case_label: &str, source: &str) -> (Vec<DiagnosticDirective>, Option<ErrorDirective>, Option<StdoutDirective>) {
    let trivia = match telos_ast::scan_comment_trivia(source) {
        Ok(trivia) => trivia,
        Err(_) => {
            // Parse/lex-negative fixtures can contain intentional lexical errors in the body;
            // scan only the leading header/comment prefix for module-level directives.
            let mut prefix_end = 0usize;
            for line in source.split_inclusive('\n') {
                let t = line.trim();
                if t.is_empty() || t.starts_with("@!") || t.starts_with("//") {
                    prefix_end += line.len();
                } else {
                    break;
                }
            }
            telos_ast::scan_comment_trivia(&source[..prefix_end]).unwrap_or_else(|err| panic!("[{case_label}] header comment trivia scan failed: {err:?}"))
        }
    };
    let mut diagnostics = Vec::new();
    let mut error_dir = None;
    let mut stdout_dir = None;

    for block in form_doc_blocks(source, &trivia) {
        let parsed = parse_documentation(&block);
        for directive in parsed.document.directives {
            let DocDirectiveSyntax::Expect {
                namespace,
                options,
                payload,
                is_multiline_literal,
                ..
            } = directive
            else {
                continue;
            };
            match namespace {
                ExpectationNamespace::Diagnostic => {
                    let code = decode_expectation_string_payload(&payload, is_multiline_literal)
                        .unwrap_or_else(|err| panic!("[{case_label}] invalid @expect.diagnostic payload: {err}"));
                    let mut phase = None;
                    let mut message = None;
                    for opt in options.iter() {
                        match opt.name.as_ref() {
                            "phase" => phase = Some(opt.value.trim().to_string()),
                            "message" => {
                                let decoded = decode_expectation_string_payload(&opt.value, false)
                                    .unwrap_or_else(|err| panic!("[{case_label}] invalid diagnostic message option: {err}"));
                                message = Some(decoded);
                            }
                            _ => {}
                        }
                    }
                    diagnostics.push(DiagnosticDirective { code, phase, message });
                }
                ExpectationNamespace::Error => {
                    let message = decode_expectation_string_payload(&payload, is_multiline_literal)
                        .unwrap_or_else(|err| panic!("[{case_label}] invalid @expect.error payload: {err}"));
                    let mut error_type = None;
                    for opt in options.iter() {
                        if matches!(opt.name.as_ref(), "type" | "kind") {
                            let val = opt.value.trim();
                            let decoded = if val.starts_with('"') {
                                decode_expectation_string_payload(val, false).unwrap_or_else(|_| val.to_string())
                            } else {
                                val.to_string()
                            };
                            error_type = Some(decoded);
                        }
                    }
                    error_dir = Some(ErrorDirective { error_type, message });
                }
                ExpectationNamespace::Stdout => {
                    let expected = decode_expectation_string_payload(&payload, is_multiline_literal)
                        .unwrap_or_else(|err| panic!("[{case_label}] invalid @expect.stdout payload: {err}"));
                    let exact = options.iter().any(|o| o.name.as_ref() == "exact" && o.value.trim() == "true");
                    stdout_dir = Some(StdoutDirective { expected, exact });
                }
                _ => {}
            }
        }
    }

    (diagnostics, error_dir, stdout_dir)
}

fn target_range(target: &ExpectationTargetKind) -> Option<SourceRange> {
    match target {
        ExpectationTargetKind::Initializer { range, .. } | ExpectationTargetKind::Expression { range, .. } => Some(*range),
        ExpectationTargetKind::Module | ExpectationTargetKind::Declaration { .. } => None,
    }
}

fn build_observation_sites(case_label: &str, attached: &[AttachedExpectation], snapshot: &telos_semantic::SemanticSnapshot) -> (ExpectationObserver, usize) {
    let mut by_range: BTreeMap<SourceRange, Vec<RuntimeExpectationOracle>> = BTreeMap::new();
    let mut count = 0usize;
    for exp in attached {
        let Some(range) = target_range(&exp.target) else {
            continue;
        };
        match exp.namespace {
            ExpectationNamespace::Value => {
                let pattern: ExpectValuePattern = parse_expect_value_pattern(&exp.payload)
                    .unwrap_or_else(|err| panic!("[{case_label}] invalid @expect value pattern `{}`: {err}", exp.payload));
                let tolerance = parse_expect_tolerance(&exp.options).unwrap_or_else(|err| panic!("[{case_label}] invalid @expect tolerance: {err}"));
                by_range.entry(range).or_default().push(RuntimeExpectationOracle::Value { pattern, tolerance });
                count += 1;
            }
            ExpectationNamespace::Class => {
                let expected_name = if exp.payload.trim().starts_with('"') {
                    decode_expectation_string_payload(&exp.payload, exp.is_multiline_literal)
                        .unwrap_or_else(|err| panic!("[{case_label}] invalid @expect.class: {err}"))
                } else {
                    exp.payload.trim().to_string()
                };
                by_range.entry(range).or_default().push(RuntimeExpectationOracle::Class {
                    expected_name: expected_name.into(),
                });
                count += 1;
            }
            ExpectationNamespace::TypeRuntime => {
                let callable = match &exp.target {
                    ExpectationTargetKind::Initializer { callable, .. } | ExpectationTargetKind::Expression { callable, .. } => callable,
                    _ => panic!("[{case_label}] runtime type target must be an expression or initializer"),
                };
                let (store, ty) = resolve_expected_type_in_isolated_store(snapshot, &exp.module, callable, &exp.payload)
                    .unwrap_or_else(|err| panic!("[{case_label}] runtime type oracle: {err}"));
                let bundle =
                    telos_semantic::metadata::MetadataExporter::new(&store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimeMinimal)
                        .with_project_universe(&snapshot.module_products.universe)
                        .build_bundle(&[(&exp.module, "expectation", ty)])
                        .unwrap_or_else(|err| panic!("[{case_label}] runtime type export: {err}"));
                telos_type_meta::validate::validate_metadata_bundle(&bundle, &telos_type_meta::validate::ValidationLimits::default())
                    .unwrap_or_else(|err| panic!("[{case_label}] invalid runtime type metadata: {err}"));
                let form = bundle.runtime_roots.first().expect("expectation root").form;
                by_range.entry(range).or_default().push(RuntimeExpectationOracle::IsolatedTypeRuntime {
                    bundle: Arc::new(bundle),
                    form,
                });
                count += 1;
            }
            _ => {}
        }
    }

    let mut observer = ExpectationObserver::new();
    for (idx, (range, oracles)) in by_range.into_iter().enumerate() {
        observer.register_site(RegisteredObservationSite {
            site_id: u32::try_from(idx).expect("site_id fits u32"),
            range,
            oracles,
        });
    }
    (observer, count)
}

fn assert_semantic_results_pass(case_label: &str, results: &[ExpectationResult]) {
    let failures: Vec<&ExpectationResult> = results
        .iter()
        .filter(|r| matches!(r.status, ExpectationOutcomeStatus::Fail | ExpectationOutcomeStatus::Blocked))
        .collect();
    assert!(failures.is_empty(), "[{case_label}] semantic expectations failed: {failures:#?}");
}

fn semantic_diagnostic_lines(diagnostics: &ProgramSemanticDiagnostics) -> Vec<String> {
    diagnostics
        .iter()
        .flat_map(|(_, diagnostics)| diagnostics.iter())
        .map(|diagnostic| format!("[{}] {}", diagnostic.code, diagnostic.message))
        .collect()
}

fn outcome_summary(outcome: &CorpusOutcome) -> String {
    match outcome {
        CorpusOutcome::Success => "success".to_string(),
        CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Semantic(diagnostics)) => {
            let all = semantic_diagnostic_lines(diagnostics);
            if all.is_empty() {
                "semantic compile failure without diagnostics".to_string()
            } else {
                all.join("; ")
            }
        }
        CorpusOutcome::ProgramCompileFailure(error) => format!("program compile failure: {error}"),
        CorpusOutcome::BytecodeParseFailure(error) => format!("bytecode parse failure: {error}"),
        CorpusOutcome::BytecodeCompileFailure(error) => format!("bytecode compile failure: {error}"),
        CorpusOutcome::BootstrapFailure(error) => format!("VM bootstrap failure: {error}"),
        CorpusOutcome::IoFailure(error) => format!("I/O failure: {error}"),
        CorpusOutcome::RuntimeFailure(error) => format!("runtime failure: {error}"),
    }
}

fn run_parse_negative_case(case_label: &str, source: &str) {
    let header = telos_ast::parse_module_header(source, 0);
    assert!(
        header.errors.is_empty(),
        "[{case_label}] malformed module header in parse-negative fixture: {:?}",
        header.errors
    );
    let parse = telos_ast::parser::parse(source, 0);
    assert!(!parse.errors.is_empty(), "[{case_label}] expected parse failure, but parsing succeeded");
    let (diag_dirs, _, _) = extract_raw_directives(case_label, source);
    let parse_dirs: Vec<_> = diag_dirs.into_iter().filter(|d| d.phase.as_deref() == Some("parse")).collect();
    assert!(
        !parse_dirs.is_empty(),
        "[{case_label}] parse-negative fixture requires `@expect.diagnostic(phase: parse)`"
    );
    for expected in &parse_dirs {
        let matched = parse.errors.iter().any(|err| {
            err.code() == expected.code
                && expected
                    .message
                    .as_ref()
                    .is_none_or(|msg| err.kind.to_string() == *msg || err.to_string().contains(msg))
        });
        assert!(
            matched,
            "[{case_label}] expected parse diagnostic `{}` (msg: {:?}), got: {:?}",
            expected.code, expected.message, parse.errors
        );
    }
    if case_label == "tuples/negative/immutable_ordinal.telos" {
        let error = &parse.errors[0];
        assert_eq!(&source[error.range.start as usize..error.range.end as usize], "=");
        assert!(format!("{error:?}").contains("an immutable Tuple ordinal cannot be assigned"));
    }
}

fn run_positive_or_runtime_negative(
    case_label: &str,
    path: &Path,
    source: &str,
    policy: &AuthenticatedModuleTestPolicy,
    negative: bool,
    expected_phase: ExpectedFailurePhase,
    compilation_session: &mut ProgramCompilationSession,
    product_mode: ProductOptimizationMode,
) {
    let (diag_dirs, error_dir, stdout_dir) = extract_raw_directives(case_label, source);

    if negative {
        match policy.phase {
            RequestedPhase::Parse => {
                assert!(
                    matches!(expected_phase, ExpectedFailurePhase::Any | ExpectedFailurePhase::Parse),
                    "[{case_label}] lane expects {expected_phase}, fixture declares @!phase.parse"
                );
                run_parse_negative_case(case_label, source);
                return;
            }
            RequestedPhase::Check => {
                assert!(
                    matches!(expected_phase, ExpectedFailurePhase::Any | ExpectedFailurePhase::Semantic),
                    "[{case_label}] lane expects {expected_phase}, fixture declares @!phase.check"
                );
            }
            RequestedPhase::Compile => {
                assert!(
                    matches!(expected_phase, ExpectedFailurePhase::Any | ExpectedFailurePhase::Compile),
                    "[{case_label}] lane expects {expected_phase}, fixture declares @!phase.compile"
                );
            }
            RequestedPhase::Run | RequestedPhase::Auto => {
                assert!(
                    matches!(expected_phase, ExpectedFailurePhase::Any | ExpectedFailurePhase::Runtime),
                    "[{case_label}] lane expects {expected_phase}, fixture declares @!phase.run"
                );
            }
        }
    } else if policy.phase == RequestedPhase::Parse {
        panic!("[{case_label}] positive fixture cannot declare @!phase.parse");
    }

    let mut options = ProgramCompilationOptions::default();
    options.observe_expectations = !negative || matches!(policy.phase, RequestedPhase::Run | RequestedPhase::Auto);

    #[cfg(feature = "test-timings")]
    let compile_started = Instant::now();
    let compile_res = compilation_session.compile_fixture_with_options(path, source, policy.compile_mode, &options);
    #[cfg(feature = "test-timings")]
    {
        let mut timing = compilation_session.last_fixture_timing().clone();
        let _ = compile_started;
        timing.print_if_enabled(case_label);
    }

    let program = match compile_res {
        Ok(program) => {
            if negative && matches!(policy.phase, RequestedPhase::Check | RequestedPhase::Compile) {
                panic!("[{case_label}] negative fixture ({:?}) unexpectedly compiled", policy.phase);
            }
            program
        }
        Err(ProgramCompileError::Semantic(sem_err)) => {
            if !negative || policy.phase != RequestedPhase::Check {
                let summary = outcome_summary(&CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Semantic(sem_err)));
                panic!("[{case_label}] unexpected semantic failure: {summary}");
            }
            let snapshot = sem_err
                .snapshot
                .as_ref()
                .unwrap_or_else(|| panic!("[{case_label}] semantic error lacked SemanticSnapshot"));
            let mut entries = snapshot
                .sources
                .iter()
                .filter(|(_, unit)| unit.text.as_ref() == source && unit.source.as_ref().is_some_and(|location| location.display_path == path));
            let (entry, _) = entries
                .next()
                .unwrap_or_else(|| panic!("[{case_label}] semantic snapshot lacks the authenticated fixture source"));
            assert!(entries.next().is_none(), "[{case_label}] ambiguous fixture identity");
            let attached =
                attach_module_expectations(snapshot, entry).unwrap_or_else(|err| panic!("[{case_label}] attach expectations failed: {}", err.message));
            let results = evaluate_semantic_expectations(snapshot, &attached);
            assert_semantic_results_pass(case_label, &results);
            assert!(
                results
                    .iter()
                    .any(|r| r.namespace == ExpectationNamespace::Diagnostic && r.status == ExpectationOutcomeStatus::Pass),
                "[{case_label}] no @expect.diagnostic matched semantic error: {results:#?}"
            );
            return;
        }
        Err(ProgramCompileError::Parse(parse_err)) => {
            panic!("[{case_label}] unexpected parse error: {parse_err:?}");
        }
        Err(other) => {
            if negative && policy.phase == RequestedPhase::Compile {
                assert!(
                    !diag_dirs.is_empty(),
                    "[{case_label}] compile-negative fixture requires `@expect.diagnostic(phase: compile)`"
                );
                let rendered = other.to_string();
                for expected in &diag_dirs {
                    let matched = rendered.contains(&expected.code) && expected.message.as_ref().is_none_or(|msg| rendered.contains(msg));
                    assert!(
                        matched,
                        "[{case_label}] compile failure `{rendered}` did not match `{}` (msg: {:?})",
                        expected.code, expected.message
                    );
                }
                return;
            }
            panic!("[{case_label}] compilation failed: {other}");
        }
    };

    let snapshot = program.semantic_snapshot.as_ref().expect("compiled program retains semantic snapshot");
    let attached =
        attach_module_expectations(snapshot, &program.entry).unwrap_or_else(|err| panic!("[{case_label}] attach expectations failed: {}", err.message));
    let sem_results = evaluate_semantic_expectations(snapshot, &attached);
    assert_semantic_results_pass(case_label, &sem_results);

    if !negative && policy.phase == RequestedPhase::Check {
        assert!(
            sem_results.iter().any(|r| r.status == ExpectationOutcomeStatus::Pass),
            "[{case_label}] @!phase.check positive fixture had no evaluated semantic expectations"
        );
        return;
    }

    let (observer, runtime_site_count) = build_observation_sites(case_label, &attached, snapshot);
    let sink = BufferedOutput::new();
    let handle = sink.handle();
    let mut vm = VM::try_new_with_output(Box::new(sink)).unwrap_or_else(|err| panic!("[{case_label}] VM bootstrap failed: {err}"));
    vm.product_optimization_mode = product_mode;
    vm.compile_mode = policy.compile_mode;
    vm.strip_contract_metadata = policy.retain_contract_metadata == Some(false);
    vm.expectation_observer = Some(observer);

    let run_result = vm.run_compiled(&program);
    let stdout_bytes = handle.bytes();

    if negative {
        let expected_err = error_dir
            .as_ref()
            .unwrap_or_else(|| panic!("[{case_label}] runtime-negative fixture requires `@expect.error`"));
        let err = match run_result {
            Ok(()) => panic!(
                "[{case_label}] expected runtime failure, but execution succeeded. stdout:\n{}",
                String::from_utf8_lossy(&stdout_bytes)
            ),
            Err(err) => err,
        };
        assert!(matches!(err, VmDriveError::Guest(_)), "[{case_label}] expected a guest error, got {err:?}");
        let err_display = err.to_string();
        let err_debug = format!("{err:?}");
        if let Some(expected_type) = &expected_err.error_type {
            if expected_type == "DuplicateProductLabel"
                && matches!(
                    case_label,
                    "tuples/negative/duplicate_computed_label.telos" | "tuples/negative/duplicate_expansion_label.telos"
                )
            {
                fn tuple_duplicate(error: &PhError) -> bool {
                    match error {
                        PhError::Runtime(telos_core::error::RuntimeError::DuplicateProductLabel { product, label }) => {
                            product.starts_with("Tuple") && label == "name"
                        }
                        PhError::NativeOrigin { source, .. } => tuple_duplicate(source),
                        PhError::ModuleInitialization(init) => match init.failure.as_ref() {
                            telos_core::modules::ModuleFailure::Initializer { cause } => tuple_duplicate(cause),
                            telos_core::modules::ModuleFailure::Dependency { .. } => false,
                        },
                        _ => false,
                    }
                }
                assert!(
                    matches!(&err, VmDriveError::Guest(error) if tuple_duplicate(error)),
                    "[{case_label}] expected duplicate Tuple label name, got {err_debug}"
                );
            }
            let is_guest_compile = matches!(err, VmDriveError::Guest(PhError::Compile(_)));
            assert!(
                err_debug.contains(expected_type)
                    || err_display.contains(expected_type)
                    || (is_guest_compile && (expected_type == "CompileError" || expected_type == "RuntimeError")),
                "[{case_label}] runtime error `{err_debug}` did not match expected type `{expected_type}`"
            );
        }
        assert!(
            err_display.contains(&expected_err.message) || err_debug.contains(&expected_err.message),
            "[{case_label}] runtime error `{err_display}` did not match expected message `{}`",
            expected_err.message
        );
        if let Some(stdout_exp) = &stdout_dir {
            matches_expected_stdout(&stdout_bytes, &stdout_exp.expected, stdout_exp.exact)
                .unwrap_or_else(|e| panic!("[{case_label}] pre-error stdout mismatch: {e}"));
        }
        return;
    }

    if let Err(err) = run_result {
        panic!("[{case_label}] execution failed: {err}");
    }

    let observer = vm.expectation_observer.take().expect("expectation observer preserved after run_compiled");
    if let Err(errors) = observer.verify_all_non_vacuous() {
        panic!("[{case_label}] runtime expectations failed: {errors:#?}");
    }

    if let Some(stdout_exp) = &stdout_dir {
        matches_expected_stdout(&stdout_bytes, &stdout_exp.expected, stdout_exp.exact).unwrap_or_else(|e| panic!("[{case_label}] {e}"));
    }

    let sem_evaluated_count = sem_results.iter().filter(|r| r.status == ExpectationOutcomeStatus::Pass).count();
    assert!(
        stdout_dir.is_some() || runtime_site_count > 0 || sem_evaluated_count > 0,
        "[{case_label}] fixture has no active TelosDoc expectations"
    );
}

const GROUPS: &[&str] = &[
    "arithmetic",
    "bindings",
    "booleans",
    "bytes",
    "classes",
    "classes/implementations",
    "classes/traits",
    "collections",
    "collections/ranges",
    "concurrency",
    "control_flow",
    "control_flow/loops",
    "data",
    "decorators",
    "dispatch",
    "dispatch/dnu",
    "errors",
    "functional",
    "functions",
    "indexing",
    "iteration",
    "iteration/protocols",
    "lexical",
    "math",
    "membership",
    "option",
    "option/combinators",
    "path",
    "patterns",
    "printing",
    "random",
    "reflection",
    "reflection/methods",
    "streams",
    "strings",
    "system",
    "time",
    "tuples",
    "typing",
    "values",
];

const HELPERS: &[&str] = &["classes/lib/point_holder.telos"];

/// Discover recursively and assign every source to the most specific registered group.
fn discover_cases() -> Vec<(String, PathBuf)> {
    fn visit(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
            let path = entry.expect("corpus directory entry").path();
            if path.is_dir() {
                visit(&path, found);
            } else if path.file_name().and_then(|n| n.to_str()).is_some_and(is_telos_source_file_name) {
                found.push(path);
            }
        }
    }
    let mut files = Vec::new();
    visit(&corpus_root(), &mut files);
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let name = case_name(&path).replace('\\', "/");
            if HELPERS.contains(&name.as_str()) {
                let source = fs::read_to_string(&path).expect("read corpus helper");
                assert!(!source.lines().any(|line| line.trim() == "@!test"), "helper {name} declares a test");
                return None;
            }
            assert!(!name.split('/').any(|part| part == "lib"), "unregistered corpus helper {name}");
            let group = GROUPS
                .iter()
                .filter(|g| name.strip_prefix(**g).is_some_and(|tail| tail.starts_with('/')))
                .max_by_key(|g| g.len())
                .unwrap_or_else(|| panic!("unregistered corpus source {name}"));
            Some(((*group).to_string(), path))
        })
        .collect()
}

fn normalize_selector(selector: &str) -> String {
    let selector = selector.trim().replace('\\', "/");
    let selector = selector.trim_start_matches("./").trim_end_matches('/');
    assert!(
        !selector.is_empty() && !selector.split('/').any(|part| part == "." || part == ".." || part.is_empty()),
        "invalid corpus selector {selector:?}"
    );
    selector.to_string()
}

pub fn group_matches(prefix: &str, group: &str) -> bool {
    group == prefix || group.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('.'))
}

fn selected_cases() -> Vec<(String, PathBuf)> {
    static SELECTED: std::sync::OnceLock<Vec<(String, PathBuf)>> = std::sync::OnceLock::new();
    SELECTED
        .get_or_init(|| {
            let cases = discover_cases();
            let case_selectors = std::env::var("TELOS_CORPUS_CASE").ok().map(|filter| {
                let selectors: Vec<_> = filter.split(',').map(str::trim).filter(|s| !s.is_empty()).map(normalize_selector).collect();
                assert!(!selectors.is_empty(), "empty TELOS_CORPUS_CASE");
                for selector in &selectors {
                    let matches: Vec<_> = cases
                        .iter()
                        .filter(|(_, path)| selector_matches(selector, &case_name(path).replace('\\', "/")))
                        .collect();
                    assert!(!matches.is_empty(), "unknown corpus selector {selector:?}");
                    if !selector.contains('/') {
                        let exact_stems = matches
                            .iter()
                            .filter(|(_, p)| p.file_stem().and_then(|s| s.to_str()) == Some(selector.as_str()))
                            .count();
                        assert!(exact_stems <= 1, "ambiguous corpus stem {selector:?}; use a relative path");
                    }
                }
                selectors
            });
            let group_selectors = std::env::var("TELOS_CORPUS_GROUP").ok().map(|filter| {
                let selectors: Vec<_> = filter.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
                assert!(!selectors.is_empty(), "empty TELOS_CORPUS_GROUP");
                for selector in &selectors {
                    assert!(
                        telos_modules::testing_header::is_valid_group_namespace(selector),
                        "invalid corpus group selector {selector:?}"
                    );
                }
                selectors
            });
            let mut found_groups = std::collections::BTreeSet::new();
            let selected: Vec<_> = cases
                .into_iter()
                .filter(|(_, path)| {
                    let group_selected = if let Some(selectors) = &group_selectors {
                        let name = case_name(path);
                        let source = fs::read_to_string(path).expect("read corpus source");
                        let policy = authenticate_fixture_header(&name, path, &source);
                        if let Some(group) = policy.group.as_deref() {
                            let mut matched = false;
                            for selector in selectors {
                                if group_matches(selector, group) {
                                    found_groups.insert(selector.clone());
                                    matched = true;
                                }
                            }
                            matched
                        } else {
                            false
                        }
                    } else {
                        true
                    };
                    group_selected
                        && case_selectors
                            .as_ref()
                            .is_none_or(|selectors| selectors.iter().any(|s| selector_matches(s, &case_name(path).replace('\\', "/"))))
                })
                .collect();
            if let Some(selectors) = group_selectors {
                for selector in selectors {
                    assert!(found_groups.contains(&selector), "unknown corpus group selector {selector:?}");
                }
            }
            assert!(!selected.is_empty(), "corpus selectors matched no drivers");
            selected
        })
        .clone()
}

pub fn selector_matches(selector: &str, name: &str) -> bool {
    if selector.contains('/') || name.split('/').next() == Some(selector) {
        name == selector || name.strip_prefix(selector).is_some_and(|tail| tail.starts_with('/'))
    } else {
        Path::new(name).file_stem().and_then(|s| s.to_str()).is_some_and(|stem| stem.contains(selector))
    }
}

fn modes(tuple: bool) -> Vec<ProductOptimizationMode> {
    use ProductOptimizationMode::{Disabled, Enabled};
    match std::env::var("TELOS_CORPUS_MODE").as_deref() {
        Ok("disabled") => vec![Disabled],
        Ok("enabled") => vec![Enabled],
        Ok("both") => vec![Disabled, Enabled],
        Err(_) if tuple => vec![Disabled, Enabled],
        Err(_) => vec![Enabled],
        Ok(other) => panic!("unknown TELOS_CORPUS_MODE {other:?}"),
    }
}

fn check_cases(label: &str, pending: bool, negative: bool, expected_phase: ExpectedFailurePhase) {
    let group = if pending { format!("{label}/pending") } else { label.to_string() };
    let cases: Vec<_> = selected_cases().into_iter().filter(|(owner, _)| owner == &group).collect();
    if cases.is_empty() {
        assert!(
            (std::env::var_os("TELOS_CORPUS_CASE").is_some() || std::env::var_os("TELOS_CORPUS_GROUP").is_some()),
            "empty corpus group {group}"
        );
        return;
    }
    execute_cases(cases, label == "tuples", negative, expected_phase, modes(label == "tuples"));
}

fn is_negative_case(name: &str) -> bool {
    name.split('/').any(|part| part == "negative")
}

/// Runs the drivers owned by one registered subject directory.
pub fn check_subject(label: &str) {
    let cases: Vec<_> = selected_cases()
        .into_iter()
        .filter(|(owner, path)| owner == label && !case_name(path).split('/').any(|part| part == "pending"))
        .collect();
    if cases.is_empty() {
        assert!(
            std::env::var_os("TELOS_CORPUS_CASE").is_some() || std::env::var_os("TELOS_CORPUS_GROUP").is_some(),
            "empty corpus group {label}"
        );
        return;
    }
    let (negative, positive): (Vec<_>, Vec<_>) = cases.into_iter().partition(|(_, path)| is_negative_case(&case_name(path)));
    if !positive.is_empty() {
        execute_cases(positive, false, false, ExpectedFailurePhase::Any, modes(false));
    }
    if !negative.is_empty() {
        execute_cases(negative, false, true, ExpectedFailurePhase::Any, modes(false));
    }
}

fn execute_cases(cases: Vec<(String, PathBuf)>, tuple: bool, negative: bool, expected_phase: ExpectedFailurePhase, modes: Vec<ProductOptimizationMode>) {
    let group = &cases.first().expect("nonempty corpus selection").0;
    eprintln!(
        "CORPUS GROUP {group}: {} drivers, {} modes, {} outcomes",
        cases.len(),
        modes.len(),
        cases.len() * modes.len()
    );
    for (_, path) in &cases {
        eprintln!("CORPUS SELECT {}", case_name(path));
    }
    let mut passed = 0;
    let mut failures = Vec::new();
    for (_, case_path) in cases {
        let case_label = case_name(&case_path);
        let source = fs::read_to_string(&case_path).unwrap_or_else(|err| panic!("read {case_label}: {err}"));
        let policy = authenticate_fixture_header(&case_label, &case_path, &source);
        let negative = negative || (tuple && case_label.starts_with("tuples/negative/"));
        for &mode in &modes {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if negative && policy.phase == RequestedPhase::Parse {
                    assert!(
                        matches!(expected_phase, ExpectedFailurePhase::Any | ExpectedFailurePhase::Parse),
                        "[{case_label}] lane expects {expected_phase}, fixture declares @!phase.parse"
                    );
                    run_parse_negative_case(&case_label, &source);
                } else {
                    // Each mode starts from the same canonical image. A previous
                    // fixture's overlay must never become the next mode's parent.
                    let mut session = ProgramCompilationSession::standalone().expect("standalone corpus compilation session");
                    run_positive_or_runtime_negative(&case_label, &case_path, &source, &policy, negative, expected_phase, &mut session, mode);
                }
            }));
            match result {
                Ok(()) => {
                    passed += 1;
                    eprintln!("CORPUS PASS {case_label} {mode:?}");
                }
                Err(payload) => {
                    let detail = payload
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| payload.downcast_ref::<&str>().copied())
                        .unwrap_or("non-string panic");
                    failures.push(format!("{case_label} {mode:?}: {detail}"));
                    eprintln!("CORPUS FAIL {case_label} {mode:?}");
                }
            }
        }
    }
    eprintln!("CORPUS SUMMARY {passed} passed, {} failed", failures.len());
    assert!(failures.is_empty(), "corpus failures:\n{}", failures.join("\n"));
}

/// Runs tuple drivers through the same authenticated expectation path as other corpus cases.
pub fn check_tuple_cases() {
    check_cases("tuples", false, false, ExpectedFailurePhase::Any);
}

/// Regresses checked-source identity across mixed tuple expansion in both modes.
pub fn check_tuple_mixed_expansion() {
    let name = "tuples/construction/mixed_expansion.telos";
    let cases: Vec<_> = selected_cases().into_iter().filter(|(_, p)| case_name(p) == name).collect();
    if cases.is_empty() && (std::env::var_os("TELOS_CORPUS_CASE").is_some() || std::env::var_os("TELOS_CORPUS_GROUP").is_some()) {
        return;
    }
    assert_eq!(cases.len(), 1, "missing mixed expansion regression");
    execute_cases(cases, true, false, ExpectedFailurePhase::Any, modes(true));
}

/// Runs exactly one relative driver when selected by the dedicated Cargo test.
pub fn check_single_case() {
    if std::env::var_os("TELOS_CORPUS_SINGLE").is_none() {
        return;
    }
    let selector = std::env::var_os("TELOS_CORPUS_CASE").expect("single case requires TELOS_CORPUS_CASE");
    let selector = normalize_selector(selector.to_str().expect("UTF-8 corpus path"));
    assert!(
        selector.ends_with(".telos") && selector.contains('/'),
        "single-case execution requires a relative .telos path"
    );
    let cases: Vec<_> = discover_cases().into_iter().filter(|(_, p)| case_name(p) == selector).collect();
    assert_eq!(cases.len(), 1, "unknown or duplicate corpus path {selector}");
    let group = &cases[0].0;
    let tuple = group == "tuples";
    let negative = is_negative_case(&selector);
    execute_cases(cases, tuple, negative, ExpectedFailurePhase::Any, modes(tuple));
}

/// Checks the registry, headers and expectation presence without compiling the drivers.
pub fn check_inventory() {
    let mut unique = std::collections::BTreeSet::new();
    for group in GROUPS {
        assert!(unique.insert(*group), "duplicate corpus group {group}");
        assert!(corpus_root().join(group).is_dir(), "missing corpus group {group}");
    }
    for helper in HELPERS {
        assert!(corpus_root().join(helper).is_file(), "missing corpus helper {helper}");
    }
    let cases = discover_cases();
    let mut counts = BTreeMap::new();
    for (group, path) in &cases {
        *counts.entry(group).or_insert(0usize) += 1;
        let name = case_name(path);
        let source = fs::read_to_string(path).expect("read corpus source");
        let policy = authenticate_fixture_header(&name, path, &source);
        assert_eq!(policy.registration, RequestedRegistration::ModuleTest, "[{name}] module test required");
        assert_ne!(policy.phase, RequestedPhase::Auto, "[{name}] explicit phase required");
        assert!(policy.group.is_some(), "[{name}] explicit group required");
        if policy.group.is_some() {
            for line in source.lines() {
                let line = line.trim_start();
                let Some(doc) = line.strip_prefix("//!").or_else(|| line.strip_prefix("///")) else {
                    continue;
                };
                let doc = doc.trim_start();
                assert!(
                    !["area:", "spec:", "status:"].iter().any(|field| doc.starts_with(field)),
                    "[{name}] forbidden header field: {line}"
                );
                let words = doc.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty());
                let internal_id = words.into_iter().any(|word| {
                    ["CV", "H", "COLL", "LANG", "ACQ", "BIL", "SE", "ORD", "T"].iter().any(|prefix| {
                        word.strip_prefix(prefix)
                            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                    })
                });
                let record_id = ["ADR-", "PDR-", "TDR-", "BIL-", "SE-", "ORD-", "ACQ-"].iter().any(|prefix| {
                    doc.match_indices(prefix).any(|(index, _)| {
                        let tail = &doc[index + prefix.len()..];
                        tail.as_bytes().first().is_some_and(u8::is_ascii_digit)
                    })
                });
                let spec_section = doc.match_indices(".md").any(|(index, _)| doc[index + 3..].trim_start().starts_with('§'));
                assert!(!internal_id && !record_id && !spec_section, "[{name}] internal documentation marker: {line}");
            }
        }
        let (diagnostics, error, stdout) = extract_raw_directives(&name, &source);
        let has_expectation =
            source.lines().any(|l| l.trim_start().starts_with("/// @expect")) || !diagnostics.is_empty() || error.is_some() || stdout.is_some();
        assert!(has_expectation, "[{name}] no expectations");
        if name.contains("/negative/") || name.starts_with("syntax-errors/") || name.starts_with("compile-errors/") || name.starts_with("runtime-errors/") {
            match policy.phase {
                RequestedPhase::Parse | RequestedPhase::Check | RequestedPhase::Compile => assert!(!diagnostics.is_empty(), "[{name}] missing diagnostic"),
                RequestedPhase::Run => assert!(error.is_some(), "[{name}] missing runtime error"),
                RequestedPhase::Auto => unreachable!(),
            }
        }
    }
    eprintln!("CORPUS INVENTORY {} drivers, {} groups: {counts:?}", cases.len(), GROUPS.len());
}

/// Runs all active PASS cases in `tests/fixtures/language/<label>/`.
pub fn check_pass(label: &str) {
    check_cases(label, false, false, ExpectedFailurePhase::Any);
}

/// Runs all NEGATIVE cases in `tests/fixtures/language/<label>/`.
pub fn check_negative(label: &str) {
    check_negative_at_phase(label, ExpectedFailurePhase::Any);
}

/// Runs NEGATIVE cases and requires each case to fail in `expected_phase`.
pub fn check_negative_at_phase(label: &str, expected_phase: ExpectedFailurePhase) {
    check_cases(label, false, true, expected_phase);
}

/// Runs all PENDING cases in `tests/fixtures/language/<label>/pending/`.
#[allow(dead_code)]
pub fn check_pending(label: &str) {
    check_cases(label, true, false, ExpectedFailurePhase::Any);
}

/// Disassembles the `for`-loop fixture at `rel_path` (relative to the corpus
/// root) and asserts its taken path is a direct jump loop with no materialized
/// block / `block_call` (C-ITER-4, the U-ITER §7.1 preclusion guard).
pub fn check_for_no_block_call(rel_path: &str) {
    let path = corpus_root().join(rel_path);
    assert!(path.exists(), "missing disasm fixture: {}", path.display());
    let text = disassemble_fixture(rel_path, &path);
    assert!(
        text.contains("Loop("),
        "{rel_path}: expected a `Loop(` back-edge (a direct jump loop) in the disassembly, got:\n{text}"
    );
    assert!(
        !text.contains("Closure("),
        "{rel_path}: the `for` chunk must emit NO `Closure(` (no materialized block / block_call on \
         the taken path, C-ITER-4), but the disassembly contains one:\n{text}"
    );
}

/// Asserts the U-ITERABLE Route B zero-allocation loop properties.
pub fn check_for_zero_alloc_loop(rel_path: &str) {
    let path = corpus_root().join(rel_path);
    assert!(path.exists(), "missing disasm fixture: {}", path.display());
    let text = disassemble_fixture(rel_path, &path);
    assert!(
        text.contains("JumpIfNone("),
        "{rel_path}: expected `JumpIfNone(` in the disassembly, got:\n{text}"
    );
    assert!(!text.contains("isSome"), "{rel_path}: expected NO `isSome` in the disassembly, got:\n{text}");
    assert!(
        !text.contains("unwrapOr"),
        "{rel_path}: expected NO `unwrapOr` in the disassembly, got:\n{text}"
    );
    assert!(
        !text.contains("WrapSome"),
        "{rel_path}: expected NO `WrapSome` in the disassembly, got:\n{text}"
    );
}

/// Asserts the disassembly of `rel_path` contains NO `WrapSome` opcode.
pub fn check_for_no_wrapsome(rel_path: &str) {
    let path = corpus_root().join(rel_path);
    assert!(path.exists(), "missing disasm fixture: {}", path.display());
    let text = disassemble_fixture(rel_path, &path);
    assert!(
        !text.contains("WrapSome"),
        "{rel_path}: expected NO `WrapSome` in the disassembly, got:\n{text}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "lane expects runtime")]
    fn wrong_phase_cannot_satisfy_a_negative_case() {
        let path = corpus_root().join("tuples/negative/immutable_ordinal.telos");
        execute_cases(
            vec![("tuples".into(), path)],
            true,
            true,
            ExpectedFailurePhase::Runtime,
            vec![ProductOptimizationMode::Disabled],
        );
    }

    #[test]
    #[should_panic(expected = "expected parse diagnostic")]
    fn wrong_parse_diagnostic_cannot_satisfy_a_negative_case() {
        let source = "@!test\n@!phase.parse\n//! @expect.diagnostic(phase: parse) \"incorrect.code\"\nlet x = (\n";
        run_parse_negative_case("disposable_wrong_diagnostic", source);
    }

    #[test]
    fn expected_failure_phase_matches_structured_outcomes() {
        let runtime = CorpusOutcome::RuntimeFailure(VmDriveError::Guest(PhError::Runtime(telos_core::error::RuntimeError::AbstractClass {
            class: "Bool",
        })));
        let semantic = CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Semantic(ProgramSemanticDiagnostics::default()));
        let parse = CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Parse(SyntaxError {
            kind: telos_ast::error::SyntaxErrorKind::InvalidToken,
            range: 0..0,
        }));
        let compile = CorpusOutcome::ProgramCompileFailure(ProgramCompileError::Io("compiler failure".into()));

        assert!(ExpectedFailurePhase::Any.matches(&runtime));
        assert!(ExpectedFailurePhase::Runtime.matches(&runtime));
        assert!(!ExpectedFailurePhase::Semantic.matches(&runtime));
        assert!(ExpectedFailurePhase::Semantic.matches(&semantic));
        assert!(!ExpectedFailurePhase::Compile.matches(&semantic));
        assert!(ExpectedFailurePhase::Parse.matches(&parse));
        assert!(!ExpectedFailurePhase::Compile.matches(&parse));
        assert!(ExpectedFailurePhase::Compile.matches(&compile));
    }
}
