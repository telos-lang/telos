use telos_core::vm::{BufferedOutput, VM};

fn run(source: &str) -> Vec<u8> {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(source.into()))
        .expect("output fixture compiles");
    let sink = BufferedOutput::new();
    let handle = sink.handle();
    let mut vm = VM::new_with_output(Box::new(sink));
    vm.run_compiled(&program).expect("output fixture runs");
    handle.bytes()
}

fn run_project(source: &str) -> Vec<u8> {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};

    let project = tempfile::tempdir().expect("temporary output project");
    std::fs::write(
        project.path().join("Archon.toml"),
        "[package]\nname = \"output_probe\"\nnamespace = \"output_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"output_probe\"\nentry = \"output_probe.main\"\n",
    )
    .expect("project manifest");
    let sources = project.path().join("src");
    std::fs::create_dir(&sources).expect("source directory");
    std::fs::write(sources.join(".telos"), "expose .main\n").expect("source manifest");
    std::fs::write(sources.join("main.telos"), source).expect("project source");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect("output project compiles");
    let sink = BufferedOutput::new();
    let handle = sink.handle();
    let mut vm = VM::new_with_output(Box::new(sink));
    vm.run_compiled(&program).expect("output project runs");
    handle.bytes()
}

#[test]
fn buffered_vm_captures_exact_print_bytes() {
    assert_eq!(run("print(1)"), b"1\n");
}

#[test]
fn display_override_stays_on_fixture_sink() {
    assert_eq!(
        run_project(
            r#"
from universe.text.format import Display
from universe.text.writer import TextWriter
class Label { init Self() {} }
impl Display for Label {
  format(_ writer: TextWriter) -> Unit { writer.write("nested") }
}
print(Label())
"#,
        ),
        b"nested\n"
    );
}

#[test]
fn separate_vms_have_independent_output_buffers() {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    let program_a = ProgramCompiler::compile_entry_selection(EntrySelection::Inline("print(1)".into())).expect("fixture A compiles");
    let program_b = ProgramCompiler::compile_entry_selection(EntrySelection::Inline("print(2)".into())).expect("fixture B compiles");

    let sink_a = BufferedOutput::new();
    let handle_a = sink_a.handle();
    let mut vm_a = VM::new_with_output(Box::new(sink_a));
    vm_a.run_compiled(&program_a).expect("fixture A runs");

    let sink_b = BufferedOutput::new();
    let handle_b = sink_b.handle();
    let mut vm_b = VM::new_with_output(Box::new(sink_b));
    vm_b.run_compiled(&program_b).expect("fixture B runs");

    assert_eq!(handle_a.bytes(), b"1\n");
    assert_eq!(handle_b.bytes(), b"2\n");
}

#[test]
fn prelude_print_and_eprint_route_independently_without_system_global() {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline("print(\"hi\")\neprint(\"oops\")".into()))
        .expect("prelude print/eprint compiles");
    let stdout = BufferedOutput::new();
    let stdout_handle = stdout.handle();
    let stderr = BufferedOutput::new();
    let stderr_handle = stderr.handle();
    let mut vm = VM::new_with_io(Box::new(stdout), Box::new(stderr));
    vm.run_compiled(&program).expect("prelude print/eprint runs");
    assert_eq!(stdout_handle.bytes(), b"hi\n");
    assert_eq!(stderr_handle.bytes(), b"oops\n");
}
