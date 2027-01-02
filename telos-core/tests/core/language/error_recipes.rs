use std::path::Path;
use telos_core::modules::compile::{CompiledProgram, ProgramCompileError};
use telos_core::modules::compile_session::ProgramCompilationSession;
use telos_core::vm::{BufferedOutput, VM};

fn output(program: &CompiledProgram) -> String {
    let sink = BufferedOutput::new();
    let handle = sink.handle();
    VM::new_with_output(Box::new(sink)).run_compiled(program).expect("execute recipe client");
    String::from_utf8(handle.bytes()).unwrap()
}

fn check_conditional_wrapper(source: &str) {
    let mut session = ProgramCompilationSession::standalone().unwrap();
    let program = session.compile_fixture(Path::new("conditional.telos"), source).unwrap();
    assert_eq!(output(&program), "at 7\nat 7\nat 7\nbad byte 0x2a\n");
}

#[test]
fn conditional_wrapper_preserves_default_display_and_erased_cause() {
    check_conditional_wrapper(include_str!("../../fixtures/modules/error_recipe_examples/conditional.telos"));
}

#[test]
fn handwritten_conditional_wrapper_without_attribute_import() {
    check_conditional_wrapper(include_str!("../../fixtures/modules/error_recipe_examples/conditional_manual.telos"));
}

#[test]
fn error_recipes_cover_five_domains_and_generic_and_erased_dispatch() {
    let mut session = ProgramCompilationSession::standalone().unwrap();
    let source = include_str!("../../fixtures/modules/error_recipe_examples/scenarios.telos");
    let program = session.compile_fixture(Path::new("scenarios.telos"), source).unwrap();
    let text = output(&program);
    assert_eq!(
        text,
        concat!(
            "bad byte 0x2a\nbad byte 0x2a\nbad byte 0x2a\nempty\n",
            "request failed\nNone\nbad byte 0x2a\ntrue\nE_BYTE\n",
            "change port 0\nexpired for demo\n",
            "TokenExpired(realm: demo, rawToken: <redacted>)\n",
        )
    );
    assert!(!text.contains("secret"), "{text}");
}

#[test]
fn recipe_edits_refresh_messages_and_remove_obsolete_witnesses() {
    let source = r#"from universe.diagnostic.attributes import error as issue
@issue("found \(actual:#04x)", help: "read again")
export data Bad(actual: Int)
fn stop(_ failure: Bad) -> Never { throw failure }
print(Bad(actual: 7).help.unwrap)
"#;
    let path = Path::new("edits.telos");
    let mut session = ProgramCompilationSession::standalone().unwrap();
    let compile = |session: &mut ProgramCompilationSession, src: &str| {
        let program = session.compile_fixture(path, src).unwrap();
        let s = program.semantic_snapshot.as_ref().unwrap();
        use telos_semantic::error_recipe::DescriptionPart;
        let (owner, plan) = s.error_recipes.iter().find(|(owner, _)| owner.name.as_ref() == "Bad").unwrap();
        let published = s.public_error_description(owner, None).expect("recipe documentation");
        let text = output(&program);
        assert_eq!(published.help, [DescriptionPart::Literal(text.trim_end())]);
        let witness = s.conformance_witness_plans.get(&plan.error).unwrap();
        (text, witness.fingerprint)
    };
    let original = compile(&mut session, source);
    assert_eq!(original.0, "read again\n");
    let changed = compile(&mut session, &source.replace("read again", "try later!"));
    assert_eq!(changed.0, "try later!\n");
    assert_eq!(changed.1, original.1);
    let rejected = |session: &mut ProgramCompilationSession, src: &str| {
        let ProgramCompileError::Semantic(errors) = session.compile_fixture(path, src).expect_err("missing recipe evidence") else {
            panic!("expected semantic diagnostic")
        };
        let mut rows = errors
            .by_module
            .values()
            .flatten()
            .map(|d| (d.primary_range, d.code.as_str(), d.message.clone()))
            .collect::<Vec<_>>();
        rows.sort();
        assert!(
            rows.iter().any(|(_, _, m)| m.contains("throw requires the final Error.raise() witness")),
            "{rows:?}"
        );
        rows
    };
    for edit in [
        source.replace("actual: Int", "actual: String").replace("actual: 7", "actual: \"bad\""),
        source.replace("actual:#04x", "missing:#04x"),
        source.replace("as issue", "as other"),
        source.replace("read again\")", "read again\", cause: #actual)"),
        source.lines().filter(|line| !line.starts_with('@')).collect::<Vec<_>>().join("\n"),
    ] {
        assert_eq!(
            rejected(&mut session, &edit),
            rejected(&mut ProgramCompilationSession::standalone().unwrap(), &edit)
        );
        assert_eq!(compile(&mut session, source), original);
    }
}
