//! Exact compiler proof for the `measure` compile-pass and compile-fail fixtures.
//!
//! Archon owns package-facing `check`, `build`, and `test`. This module owns the
//! claims the CLI cannot observe: a compile-fail fixture passes only when the
//! analyzer reports exactly the expected diagnostic codes over exactly the
//! expected source text, and no diagnostic outside the fixture module explains
//! or accompanies it. Exit status and rendered text are never the oracle.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use telos_core::modules::compile::{AnalyzedProgram, EntrySelection, ProgramAnalyzer, ProgramCompileError, ProgramCompiler};
use telos_core::typing::handle::RuntimeTypeRef;
use telos_core::typing::{MetadataPoolId, RuntimeTypeRecipe};
use telos_core::vm::BufferedOutput;
use telos_semantic::checker::analysis::{AnalysisStatus, GenericCallConformanceSource};
use telos_semantic::diagnostic::{DiagnosticSeverity, SemanticDiagnostic};
use telos_semantic::static_eval::StaticEvalOutcome;
use telos_semantic::static_value::{StaticInt, StaticValueData, StaticValueRef, StaticValueStore};
use telos_semantic::types::evidence::TypeKnowledge;
use telos_semantic::types::store::StaticArgument;
use telos_type_meta::type_node::{StaticArgumentRef, TypeNode, TypeNodeId};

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

fn data_component(values: &StaticValueStore, value: StaticValueRef, index: u32) -> StaticValueRef {
    let StaticValueData::Data(id) = values.get(value).expect("static data value is valid") else {
        panic!("expected declared data value, got {:?}", values.get(value));
    };
    values
        .get_data(*id)
        .expect("static data node exists")
        .components
        .iter()
        .find_map(|(component, value)| (component.index == index).then_some(*value))
        .unwrap_or_else(|| panic!("static data value has no component at index {index}"))
}

fn assert_rational_value(values: &StaticValueStore, value: StaticValueRef, numerator: i64, denominator: i64) {
    let StaticValueData::Data(id) = values.get(value).expect("rational value is valid") else {
        panic!("expected Rational data value, got {:?}", values.get(value));
    };
    let rational = values.get_data(*id).expect("Rational data node exists");
    let StaticValueData::Int(actual_numerator) = values.get(data_component(values, value, 0)).expect("Rational numerator is an Int") else {
        panic!("Rational numerator is not an Int");
    };
    let StaticValueData::Int(actual_denominator) = values.get(data_component(values, value, 1)).expect("Rational denominator is an Int") else {
        panic!("Rational denominator is not an Int");
    };
    assert_eq!(actual_numerator, &StaticInt::Small(numerator), "Rational numerator");
    assert_eq!(actual_denominator, &StaticInt::Small(denominator), "Rational denominator");
    assert_eq!(rational.components.len(), 2, "Rational keeps its declared numerator and denominator components");
}

fn runtime_metadata_type_name(metadata: &telos_type_meta::SemanticMetadataBundle, ty: TypeNodeId) -> &str {
    let entry = metadata.types.get(ty.0 as usize).expect("runtime type node exists");
    let TypeNode::Nominal { declaration } = &entry.form else {
        panic!("expected a nominal runtime type node, got {:?}", entry.form);
    };
    declaration.path.last().expect("runtime nominal declaration has a name").as_ref()
}

fn assert_closed_runtime_application(
    metadata: &telos_type_meta::SemanticMetadataBundle,
    recipe: RuntimeTypeRecipe,
    origin_name: &str,
    argument_names: &[&str],
) {
    let RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool, node }) = recipe else {
        panic!("expected a closed persisted runtime type recipe, got {recipe:?}");
    };
    assert_eq!(
        pool,
        MetadataPoolId(0),
        "closed recipe points into the compiled program's persisted metadata bundle"
    );
    let entry = metadata.types.get(node.0 as usize).expect("closed runtime result node exists");
    let TypeNode::Applied { origin, arguments } = &entry.form else {
        panic!("expected an applied runtime type node, got {:?}", entry.form);
    };
    assert_eq!(runtime_metadata_type_name(metadata, *origin), origin_name, "materialized generic origin");
    assert_eq!(arguments.len(), argument_names.len(), "materialized generic argument count");
    for (argument, expected_name) in arguments.iter().zip(argument_names) {
        let StaticArgumentRef::Term(argument) = argument else {
            panic!("materialized generic argument must be a type term, got {argument:?}");
        };
        assert_eq!(runtime_metadata_type_name(metadata, *argument), *expected_name, "materialized generic argument");
    }
}

fn specialized_type(
    analyzed: &AnalyzedProgram,
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    name: &str,
) -> telos_semantic::types::id::TypeId {
    let argument = specialization
        .bindings
        .iter()
        .find(|(parameter, _)| analyzed.semantic.store.type_parameter(*parameter).name.as_ref() == name)
        .map(|(_, argument)| argument)
        .unwrap_or_else(|| panic!("call specialization has no `{name}` binding: {:?}", specialization.bindings));
    let StaticArgument::Term(ty) = argument else {
        panic!("`{name}` must specialize to a canonical type term, got {argument:?}");
    };
    *ty
}

fn static_outcome_summary(outcome: &StaticEvalOutcome) -> String {
    match outcome {
        StaticEvalOutcome::Reduced(_) => "Reduced".into(),
        StaticEvalOutcome::ReducedKinded(_) => "ReducedKinded".into(),
        StaticEvalOutcome::Symbolic(_) => "Symbolic".into(),
        StaticEvalOutcome::Invalid(error) => format!("Invalid({})", error.to_string().chars().take(180).collect::<String>()),
        StaticEvalOutcome::Unknown(_) => "Unknown".into(),
        StaticEvalOutcome::Blocked(_) => "Blocked".into(),
        StaticEvalOutcome::Dynamic(_) => "Dynamic".into(),
        StaticEvalOutcome::Recursive(_) => "Recursive".into(),
        StaticEvalOutcome::BudgetExceeded(_) => "BudgetExceeded".into(),
        StaticEvalOutcome::Cancelled => "Cancelled".into(),
    }
}

fn measure_static_failure_context(analyzed: &AnalyzedProgram) -> Vec<String> {
    const RELEVANT: &[&str] = &["gravity", "mass", "weight", "kg", "mps2", "N"];
    analyzed
        .semantic
        .static_constants()
        .iter()
        .filter(|(id, product)| RELEVANT.contains(&id.name()) && !matches!(product.outcome, StaticEvalOutcome::Reduced(_)))
        .map(|(id, product)| format!("{id}: {}", static_outcome_summary(&product.outcome)))
        .collect()
}

/// Every error the analyzer reported for the project, from either analysis outcome.
///
/// A non-semantic failure (parse, link, interface, missing entry) panics here, so it
/// can never be mistaken for the semantic diagnostic a probe is looking for.
fn semantic_errors(result: Result<AnalyzedProgram, ProgramCompileError>) -> Vec<SemanticDiagnostic> {
    match result {
        Ok(analyzed) => analyzed
            .semantic
            .all_diagnostics()
            .filter(|diag| diag.severity == DiagnosticSeverity::Error)
            .cloned()
            .collect(),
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
    FailProbe {
        fixture: "absorbed-plus-equivalent-dose",
        expected: &[("type.call.argument_mismatch", "Sv(1)")],
    },
    FailProbe {
        fixture: "energy-plus-torque",
        expected: &[("type.call.argument_mismatch", "Nm(1)")],
    },
    FailProbe {
        fixture: "frequency-plus-radioactivity",
        expected: &[("type.call.argument_mismatch", "Bq(1)")],
    },
    FailProbe {
        fixture: "unsupported-semantic-product",
        expected: &[("type.generic.constraint_unsatisfied", "N(10) * h(2)")],
    },
    FailProbe {
        fixture: "wrong-unit-observation",
        expected: &[("type.generic.constraint_unsatisfied", "km(1).in(J)")],
    },
    FailProbe {
        fixture: "static-proof-wrong-value",
        expected: &[("static.raise", "Verifier.verify()")],
    },
    FailProbe {
        fixture: "static-proof-wrong-law",
        expected: &[("static.raise", "a * b")],
    },
    FailProbe {
        fixture: "static-proof-missing-law",
        expected: &[("type.generic.constraint_unsatisfied", "kg(1) * kg(1)")],
    },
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
            .find(|diag| {
                probe
                    .expected
                    .iter()
                    .any(|(code, text)| *code == diag.code.as_str() && *text == span_text(&source, diag))
            })
            .map(|diag| diag.primary.module.clone())
            .unwrap_or_else(|| {
                panic!(
                    "{}: expected diagnostic {:?} not reported; reported {reported:?}",
                    probe.fixture, probe.expected
                )
            });

        let unrelated: Vec<_> = errors
            .iter()
            .filter(|diag| diag.primary.module != fixture_module && diag.primary.module.project != telos_modules::ProjectIdentity::Universe)
            .collect();
        assert!(
            unrelated.is_empty(),
            "{}: errors outside the fixture module must not be present: {:?}",
            probe.fixture,
            unrelated.iter().map(|diag| (diag.code.as_str(), diag.message.as_str())).collect::<Vec<_>>()
        );

        let observed: BTreeSet<(&str, &str)> = errors
            .iter()
            .filter(|diag| diag.primary.module == fixture_module)
            .map(|diag| (diag.code.as_str(), span_text(&source, diag)))
            .collect();
        let expected: BTreeSet<(&str, &str)> = probe.expected.iter().copied().collect();
        assert_eq!(
            observed, expected,
            "{}: fixture-module diagnostics differ from the exact catalog",
            probe.fixture
        );
    }
}

/// Every compile-pass fixture: each must analyze with no error diagnostic.
const COMPILE_PASS: &[&str] = &[
    "affine-difference",
    "const-data-runtime-call",
    "const-prefix-runtime-call",
    "exact-unit-observation",
    "semantic-kind-laws",
    "semantic-product",
];

#[test]
fn measure_compile_pass_fixtures_analyze_without_errors() {
    let scratch = tempfile::tempdir().expect("scratch");
    for name in COMPILE_PASS {
        let root = fixture_project(scratch.path(), "pass", name);
        let analyzed = analyze(&root).unwrap_or_else(|error| panic!("{name} must analyze as a complete program: {error}"));
        let package_errors: Vec<_> = analyzed
            .semantic
            .all_diagnostics()
            .filter(|diag| diag.severity == DiagnosticSeverity::Error && diag.primary.module.project != telos_modules::ProjectIdentity::Universe)
            .collect();
        assert!(
            package_errors.is_empty(),
            "{name} must compile with no error diagnostics: {:?}",
            package_errors
                .iter()
                .take(40)
                .map(|diag| (&diag.primary.module, diag.primary.range, diag.code.as_str(), diag.message.as_str()))
                .collect::<Vec<_>>()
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
    assert!(
        matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
        "`const weight` must reduce statically, got {}; related non-reduced constants: {:?}",
        static_outcome_summary(&product.outcome),
        measure_static_failure_context(&analyzed)
    );
    let result_type = product
        .authority
        .as_ref()
        .and_then(|authority| authority.result_type)
        .expect("weight result type");
    assert_eq!(analyzed.semantic.store.format_type(result_type), "Quantity<Force, Rational>");
    let value = product.value().expect("reduced weight value");
    let values = analyzed.semantic.static_values();
    let StaticValueData::Data(quantity_id) = values.get(value).expect("reduced weight value is valid") else {
        panic!("reduced weight must be a Quantity data value, got {:?}", values.get(value));
    };
    let quantity = values.get_data(*quantity_id).expect("weight Quantity data node exists");
    assert_eq!(quantity.owner.name.as_ref(), "Quantity");
    assert_eq!(analyzed.semantic.store.format_type(quantity.result_type), "Quantity<Force, Rational>");
    assert_rational_value(&values, data_component(&values, value, 1), 15_000, 1);

    let checked = product.checked.as_ref().expect("source weight retains checked initializer authority");
    let multiplication = checked
        .expressions
        .values()
        .find(|expression| expression.range == product.initializer_range)
        .expect("the checked initializer expression is the mass-by-gravity call");
    let callable = multiplication.callable.as_ref().expect("checked multiplication selects one callable");
    assert_eq!(callable.selector.encode(), "*(_)", "the checked `mass * gravity` operator target");
    assert_eq!(
        callable.try_declaration_owner(),
        Some(&quantity.owner),
        "the selected method belongs to Quantity"
    );
    assert_eq!(callable.side, telos_semantic::identity::DispatchSide::Instance);
    let signature = analyzed
        .semantic
        .callable_signatures()
        .get(callable)
        .expect("selected Quantity multiplication belongs to the canonical signature table");
    assert_eq!(
        &signature.callable, callable,
        "the signature table retains the exact selected callable identity"
    );
    assert_eq!(signature.owner, quantity.owner, "the checked signature has Quantity as its canonical owner");
    assert_eq!(
        signature.selector, callable.selector,
        "the signature selector agrees with the checked call target"
    );
    let specialization = multiplication
        .call_specialization
        .as_ref()
        .expect("checked multiplication carries its specialization");
    assert_eq!(&specialization.callable, callable, "specialization belongs to the selected callable");
    assert!(!specialization.bindings.is_empty(), "generic quantity multiplication is specialized");
    assert_eq!(analyzed.semantic.store.format_type(specialized_type(&analyzed, specialization, "K")), "Mass");
    assert_eq!(
        analyzed.semantic.store.format_type(specialized_type(&analyzed, specialization, "N")),
        "Rational"
    );
    assert_eq!(
        analyzed.semantic.store.format_type(specialized_type(&analyzed, specialization, "R")),
        "Acceleration"
    );
    let product_kind_evidence = specialization
        .conformances
        .iter()
        .find(|binding| binding.callee_conformance.trait_ref.declaration.name.as_ref() == "ProductKind")
        .expect("checked specialization carries ProductKind conformance evidence");
    let telos_semantic::types::parameter::TypeTerm::Canonical(subject) = &product_kind_evidence.callee_conformance.subject else {
        panic!(
            "ProductKind subject must be canonical after specialization: {:?}",
            product_kind_evidence.callee_conformance.subject
        );
    };
    assert_eq!(analyzed.semantic.store.format_type(*subject), "Mass");
    assert_eq!(product_kind_evidence.callee_conformance.trait_ref.arguments.len(), 1);
    assert_eq!(
        analyzed
            .semantic
            .store
            .format_type(product_kind_evidence.callee_conformance.trait_ref.arguments[0]),
        "Acceleration"
    );
    let GenericCallConformanceSource::Exact { evidence } = &product_kind_evidence.source else {
        panic!(
            "Mass |= ProductKind<Acceleration> must retain its selected exact witness, got {:?}",
            product_kind_evidence.source
        );
    };
    assert_eq!(analyzed.semantic.store.format_type(evidence.exact_target), "Mass");
    assert_eq!(analyzed.semantic.store.format_type(evidence.exact_trait_ref.arguments[0]), "Acceleration");
    let product_kind_surface = analyzed
        .semantic
        .trait_surfaces
        .get(&product_kind_evidence.callee_conformance.trait_ref.declaration)
        .expect("checked ProductKind trait surface");
    let output_requirement = product_kind_surface.associated_type_by_name("Output").expect("ProductKind::Output requirement");
    let output_binding = evidence
        .associated_types
        .get(&output_requirement.requirement)
        .expect("selected ProductKind evidence binds Output");
    let telos_semantic::impls::AssociatedTypeBindingValue::Type(output_type) = &output_binding.value else {
        panic!("ProductKind::Output must have an exact associated type, got {:?}", output_binding.value);
    };
    assert_eq!(analyzed.semantic.store.format_type(*output_type), "Force");
    assert_eq!(
        multiplication.knowledge.ty().map(|ty| analyzed.semantic.store.format_type(ty)).as_deref(),
        Some("Quantity<Force, Rational>"),
        "associated ProductKind output is normalized to Force"
    );
    assert!(
        checked.expressions.values().all(|expression| {
            !matches!(&expression.status, AnalysisStatus::DynamicBoundary(_)) && !matches!(&expression.knowledge, TypeKnowledge::Dynamic(_))
        }),
        "the checked mass-by-gravity initializer must not cross a Dynamic boundary"
    );
}

#[test]
fn materialized_measure_weight_keeps_its_exact_runtime_type() {
    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory for canonical Universe artifact");
    let universe = super::modules_package_chain_support::full_universe(&limits, scratch.path());
    let analyzed = ProgramAnalyzer::analyze_entry_selection_with_image(EntrySelection::Project(measure_package()), universe.formal_image.clone())
        .unwrap_or_else(|error| panic!("measure must analyze against the canonical image: {error}"));
    let compiled = ProgramCompiler::compile_analyzed(&analyzed).expect("measure compiles with its reduced constants");
    let metadata = compiled
        .semantic_metadata
        .as_deref()
        .expect("compiled program retains runtime semantic metadata");
    for (name, expected_type) in [
        ("kg", "LinearUnit<Mass>"),
        ("mps2", "LinearUnit<Acceleration>"),
        ("N", "LinearUnit<Force>"),
        ("weight", "Quantity<Force, Rational>"),
    ] {
        let product = analyzed
            .semantic
            .static_constants()
            .iter()
            .find_map(|(id, product)| (id.name() == name).then_some(product))
            .unwrap_or_else(|| panic!("missing materialized measure const `{name}`"));
        assert!(
            matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
            "`{name}` must be Reduced: {:?}",
            product.outcome
        );
        assert_eq!(
            product
                .authority
                .as_ref()
                .and_then(|authority| authority.result_type)
                .map(|ty| analyzed.semantic.store.format_type(ty))
                .as_deref(),
            Some(expected_type),
            "checked type for materialized `{name}`"
        );
        let value = product.value().expect("Reduced constant has a canonical value");
        let StaticValueData::Data(data_id) = analyzed.semantic.static_values().get(value).expect("static constant value is valid") else {
            panic!("`{name}` must be a data product for runtime materialization");
        };
        let data = analyzed.semantic.static_values().get_data(*data_id).expect("static data value exists");
        assert_eq!(analyzed.semantic.store.format_type(data.result_type), expected_type, "stored type for `{name}`");

        let module = compiled.modules.get(product.id.module()).expect("compiled owner module");
        let spec = module
            .lowering
            .static_constants
            .get(name)
            .unwrap_or_else(|| panic!("compiled lowering has no static constant `{name}`"));
        let Some(telos_core::modules::semantic_lowering::StaticConstantRuntimeDescriptor::Data { construction, .. }) = spec.runtime_descriptor.as_deref()
        else {
            panic!("`{name}` must carry a declared-data runtime construction recipe");
        };
        let (origin, arguments): (&str, &[&str]) = match name {
            "kg" => ("LinearUnit", &["Mass"]),
            "mps2" => ("LinearUnit", &["Acceleration"]),
            "N" => ("LinearUnit", &["Force"]),
            "weight" => ("Quantity", &["Force", "Rational"]),
            _ => unreachable!("the materialized constant list is fixed"),
        };
        assert_closed_runtime_application(metadata, construction.type_recipe, origin, arguments);
    }
    let output = BufferedOutput::new();
    let captured = output.handle();
    let mut vm = universe.new_vm().expect("canonical artifact VM");
    vm.set_output(Box::new(output));
    vm.run_compiled(&compiled).expect("measure initializes and runs with materialized weight");
    assert!(
        captured.bytes().ends_with(b"15000\n"),
        "runtime observes the materialized weight: {:?}",
        captured.bytes()
    );
}

#[test]
fn static_proof_project_reduces_statically_with_exact_values() {
    let root = measure_package().join("tests/projects/static-proof");
    let analyzed = analyze(&root).unwrap_or_else(|error| panic!("static-proof must analyze: {error}"));

    for name in [
        "distance",
        "weight",
        "load",
        "speed",
        "work",
        "thermal",
        "distanceKm",
        "weightN",
        "loadN",
        "speedKmph",
        "workJ",
        "thermalDeltaC",
        "staticallyVerified",
    ] {
        let product = analyzed
            .semantic
            .static_constants()
            .module_constants(&analyzed.entry)
            .find(|product| product.id().name() == name)
            .unwrap_or_else(|| panic!("missing static constant `{name}` in static-proof"));
        assert!(
            matches!(product.outcome, StaticEvalOutcome::Reduced(_)),
            "`const {name}` must reduce statically, got {:?}",
            product.outcome
        );
    }

    let values = analyzed.semantic.static_values();

    let get_val = |name: &str| {
        analyzed
            .semantic
            .static_constants()
            .module_constants(&analyzed.entry)
            .find(|p| p.id().name() == name)
            .and_then(|p| p.value())
            .unwrap_or_else(|| panic!("missing value for `{name}`"))
    };

    assert_rational_value(&values, get_val("distanceKm"), 180, 1);
    assert_rational_value(&values, get_val("weightN"), 15000, 1);
    assert_rational_value(&values, get_val("loadN"), 6000, 1);
    assert_rational_value(&values, get_val("speedKmph"), 15, 1);
    assert_rational_value(&values, get_val("workJ"), 30, 1);
    assert_rational_value(&values, get_val("thermalDeltaC"), 10, 1);

    let verified_val = values.get(get_val("staticallyVerified")).expect("staticallyVerified valid");
    assert_eq!(verified_val, &StaticValueData::Bool(true), "staticallyVerified must be true");
}

#[test]
fn static_proof_project_runs_with_exact_values() {
    let root = measure_package().join("tests/projects/static-proof");
    let analyzed = analyze(&root).unwrap_or_else(|error| panic!("static-proof must analyze: {error}"));
    let compiled = ProgramCompiler::compile_analyzed(&analyzed).expect("static-proof compiles without semantic errors");
    let output = BufferedOutput::new();
    let captured = output.handle();
    telos_core::vm::VM::new_with_output(Box::new(output))
        .run_compiled(&compiled)
        .expect("static-proof runs with materialized constants");
    let expected = "distance = 180 km\nweight = 15000 N\nload = 6000 N\nspeed = 15 km/h\nwork = 30 J\nthermal = 10 ΔC\nstatically verified = true\n";
    assert!(
        captured.bytes().ends_with(expected.as_bytes()),
        "unexpected static-proof output: {:?}",
        captured.bytes()
    );
}
