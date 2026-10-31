//! Exact compiler proof for the `measure` compile-pass and compile-fail fixtures.
//!
//! Archon owns package-facing `check`, `build`, and `test`. This module owns the
//! claims the CLI cannot observe: a compile-fail fixture passes only when the
//! analyzer reports exactly the expected diagnostic codes over exactly the
//! expected source text, and no diagnostic outside the fixture module explains
//! or accompanies it. Exit status and rendered text are never the oracle.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use telos_core::modules::compile::{AnalyzedProgram, EntrySelection, ProgramAnalyzer, ProgramCompileError};
use telos_semantic::diagnostic::{DiagnosticSeverity, SemanticDiagnostic};
use telos_semantic::static_eval::StaticEvalOutcome;
use telos_semantic::static_value::StaticValueData;

fn measure_package() -> PathBuf {
    std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/measure")).expect("measure package exists")
}

fn fixture(kind: &str, name: &str) -> PathBuf {
    measure_package().join("tests/compile").join(kind).join(format!("{name}.telos"))
}

/// Builds a scratch project whose only source is `fixture`, depending on `measure` by path.
fn fixture_project(scratch: &Path, kind: &str, name: &str) -> PathBuf {
    let root = scratch.join(format!("{kind}-{name}"));
    let source = root.join("src");
    std::fs::create_dir_all(&source).expect("create fixture source root");
    std::fs::write(
        root.join("Archon.toml"),
        format!(
            "[package]\nname = \"measure-probe\"\nnamespace = \"measure_probe\"\nversion = \"0.0.0\"\n\n[lib]\n\n[[bin]]\nname = \"measure-probe\"\nentry = \"measure_probe.main\"\n\n[dependencies]\nmeasure = {{ path = \"{}\" }}\n",
            measure_package().display()
        ),
    )
    .expect("write fixture manifest");
    std::fs::write(source.join(".telos"), "expose .main\n").expect("write fixture descriptor");
    std::fs::copy(fixture(kind, name), source.join("main.telos")).expect("copy fixture source");
    root
}

/// Every error the analyzer reported for the project, from either analysis outcome.
///
/// A non-semantic failure (parse, link, interface, missing entry) panics here, so it
/// can never be mistaken for the semantic diagnostic a probe is looking for.
fn semantic_errors(result: Result<AnalyzedProgram, ProgramCompileError>) -> Vec<SemanticDiagnostic> {
    match result {
        Ok(analyzed) => analyzed.semantic.all_diagnostics().filter(|diag| diag.severity == DiagnosticSeverity::Error).cloned().collect(),
        Err(ProgramCompileError::Semantic(diagnostics)) => diagnostics
            .iter()
            .flat_map(|(_, diags)| diags.iter())
            .filter(|diag| diag.severity == DiagnosticSeverity::Error)
            .cloned()
            .collect(),
        Err(other) => panic!("expected a semantic failure, got a non-semantic one: {other}"),
    }
}

fn analyze(root: &Path) -> Result<AnalyzedProgram, ProgramCompileError> {
    ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(root.to_path_buf()))
}

/// The exact source text under a diagnostic's primary range, or a marker when the range
/// lies outside the fixture file (a diagnostic from another module).
fn span_text<'a>(source: &'a str, diag: &SemanticDiagnostic) -> &'a str {
    source.get(diag.primary_range.start..diag.primary_range.end).unwrap_or("<outside fixture>")
}

/// A compile-fail fixture and the exact diagnostics its own source must produce.
struct FailProbe {
    fixture: &'static str,
    /// `(DiagnosticCode::as_str, exact primary source text)` for each expected error.
    expected: &'static [(&'static str, &'static str)],
}

/// Observed against the analyzer at `HEAD`. Each row is the fixture module's own error;
/// the probe fails if any other module reports an error, since such an error is an
/// unrelated failure that the negative claim must not hide behind.
const FAIL_PROBES: &[FailProbe] = &[
    FailProbe { fixture: "absorbed-plus-equivalent-dose", expected: &[("type.call.argument_mismatch", "Sv(1)")] },
    FailProbe { fixture: "energy-plus-torque", expected: &[("type.call.argument_mismatch", "Nm(1)")] },
    FailProbe { fixture: "frequency-plus-radioactivity", expected: &[("type.call.argument_mismatch", "Bq(1)")] },
    FailProbe { fixture: "unsupported-semantic-product", expected: &[("type.generic.constraint_unsatisfied", "N(10) * h(2)")] },
    FailProbe { fixture: "wrong-unit-observation", expected: &[("type.generic.constraint_unsatisfied", "km(1).in(J)")] },
];

#[test]
fn measure_compile_fail_fixtures_report_their_exact_diagnostics() {
    let scratch = tempfile::tempdir().expect("scratch");
    for probe in FAIL_PROBES {
        let root = fixture_project(scratch.path(), "fail", probe.fixture);
        let source = std::fs::read_to_string(fixture("fail", probe.fixture)).expect("read fixture");
        let errors = semantic_errors(analyze(&root));
        let reported: Vec<(&str, &str)> = errors.iter().map(|diag| (diag.code.as_str(), span_text(&source, diag))).collect();

        let fixture_module = errors
            .iter()
            .find(|diag| probe.expected.iter().any(|(code, text)| *code == diag.code.as_str() && *text == span_text(&source, diag)))
            .map(|diag| diag.primary.module.clone())
            .unwrap_or_else(|| panic!("{}: expected diagnostic {:?} not reported; reported {reported:?}", probe.fixture, probe.expected));

        let unrelated: Vec<_> = errors.iter().filter(|diag| diag.primary.module != fixture_module).collect();
        assert!(
            unrelated.is_empty(),
            "{}: errors outside the fixture module must not be present: {:?}",
            probe.fixture,
            unrelated.iter().map(|diag| (diag.code.as_str(), diag.message.as_str())).collect::<Vec<_>>()
        );

        let observed: BTreeSet<(&str, &str)> = reported.into_iter().collect();
        let expected: BTreeSet<(&str, &str)> = probe.expected.iter().copied().collect();
        assert_eq!(observed, expected, "{}: fixture-module diagnostics differ from the exact catalog", probe.fixture);
    }
}

/// Every compile-pass fixture: each must analyze with no error diagnostic.
const COMPILE_PASS: &[&str] = &[
    "affine-difference",
    "const-data-runtime-call",
    "const-prefix-runtime-call",
    "exact-unit-observation",
    "semantic-product",
];

#[test]
fn measure_compile_pass_fixtures_analyze_without_errors() {
    let scratch = tempfile::tempdir().expect("scratch");
    for name in COMPILE_PASS {
        let root = fixture_project(scratch.path(), "pass", name);
        let analyzed = analyze(&root).unwrap_or_else(|error| panic!("{name} must analyze as a complete program: {error}"));
        assert!(
            !analyzed.semantic.has_errors(),
            "{name} must compile with no error diagnostics: {:?}",
            analyzed.semantic.all_diagnostics().map(|diag| (diag.code.as_str(), diag.message.as_str())).collect::<Vec<_>>()
        );
    }
}

/// Tier-0 static proof: a checked `const` in the entry module reduces through the
/// static evaluator. The claim is the exact `Reduced` outcome, not runtime output.
#[test]
fn measure_const_data_reduces_statically_without_dynamic_boundary() {
    let scratch = tempfile::tempdir().expect("scratch");
    let root = fixture_project(scratch.path(), "pass", "const-data-runtime-call");
    let analyzed = analyze(&root).unwrap_or_else(|error| panic!("const-data-runtime-call must analyze: {error}"));
    let product = analyzed
        .semantic
        .static_constants()
        .module_constants(&analyzed.entry)
        .find(|product| product.id().name() == "thousand")
        .expect("`const thousand` is registered as a static constant of the entry module");
    assert!(
        matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
        "`const thousand = Scale(1000)` must reduce statically, got {:?}",
        product.outcome
    );
    assert!(product.value().is_some(), "a reduced constant must publish its static value");
}

#[test]
fn measure_weight_reduces_with_its_checked_quantity_type() {
    let analyzed = analyze(&measure_package()).unwrap_or_else(|error| panic!("measure must analyze: {error}"));
    let product = analyzed
        .semantic
        .static_constants()
        .module_constants(&analyzed.entry)
        .find(|product| product.id().name() == "weight")
        .expect("`const weight` is registered as a static constant of measure");
    let constants = analyzed
        .semantic
        .static_constants()
        .iter()
        .map(|(id, product)| (id.symbol().clone(), product.outcome.clone()))
        .collect::<Vec<_>>();

    assert!(
        matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
        "`const weight` must reduce statically, got {:?}; bindings={:?}; reads={:?}; constants={constants:?}",
        product.outcome,
        product.checked.as_ref().map(|checked| &checked.static_constant_bindings),
        product.checked.as_ref().map(|checked| {
            checked
                .expressions
                .values()
                .filter_map(|expression| expression.binding_read.map(|binding| (expression.range, binding)))
                .collect::<Vec<_>>()
        })
    );
    let result_type = product.authority.as_ref().and_then(|authority| authority.result_type).expect("weight result type");
    assert_eq!(analyzed.semantic.store.format_type(result_type), "Quantity<Force, Rational>");
    let value = product.value().expect("reduced weight value");
    assert!(matches!(analyzed.semantic.static_values.get(value), Ok(StaticValueData::Data(_))));
}
