//! Dedicated integration and golden tests for `telos inspect`.
//!
//! Validates the read-only observability interface for `.telosc` artifacts:
//! - All 28 subcommand engines across human and JSON output formats.
//! - JSON envelope schema adherence (`telos.artifact-inspection/v1`).
//! - Exit code conventions (`Usage = 2`, `Artifact = 4`, `Io = 6`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn universe_path() -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    assert!(
        path.is_file(),
        "Universe artifact not found at {}; run `telos universe` or ensure artifacts/universe.telosc is checked out",
        path.display()
    );
    path
}

fn inspect_cmd(args: &[&str]) -> (i32, String, String) {
    let universe = universe_path();
    let universe_str = universe.to_str().expect("utf-8 universe path");
    let mut full_args = vec!["inspect", universe_str];
    full_args.extend_from_slice(args);

    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(&full_args)
        .output()
        .expect("run telos binary");

    let code = output.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (code, stdout, stderr)
}

fn assert_json_envelope(stdout: &str, expected_topic: &str) -> serde_json::Value {
    let value: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|e| panic!("Failed to parse stdout as JSON: {e}\nOutput was:\n{stdout}"));

    assert_eq!(
        value["schema"].as_str(),
        Some("telos.artifact-inspection/v1"),
        "Envelope schema mismatch for topic '{expected_topic}'"
    );
    assert_eq!(
        value["topic"].as_str(),
        Some(expected_topic),
        "Envelope topic mismatch: expected '{expected_topic}', got {:?}",
        value["topic"].as_str()
    );
    assert!(
        value["artifact"].is_object(),
        "Envelope 'artifact' must be an object for topic '{expected_topic}'"
    );
    assert!(
        value["data"].is_object(),
        "Envelope 'data' must be an object for topic '{expected_topic}'"
    );

    value
}

#[test]
fn test_default_command_runs_summary() {
    let (code, stdout, stderr) = inspect_cmd(&[]);
    assert_eq!(code, 0, "default inspect command failed: {stderr}");
    assert!(stdout.contains("universe@0.1.0"), "expected package name in summary");
    assert!(stdout.contains("Compatibility"), "expected Compatibility section");
    assert!(stdout.contains("Sections"), "expected Sections section");
    assert!(stdout.contains("API"), "expected API section");
}

#[test]
fn test_container_overview_commands() {
    // 1. summary
    let (code, stdout, stderr) = inspect_cmd(&["summary"]);
    assert_eq!(code, 0, "summary human failed: {stderr}");
    assert!(stdout.contains("universe@0.1.0"));

    let (code, stdout, stderr) = inspect_cmd(&["summary", "--format", "json"]);
    assert_eq!(code, 0, "summary json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "summary");
    assert_eq!(json["data"]["package"].as_str(), Some("universe@0.1.0"));

    // 2. header
    let (code, stdout, stderr) = inspect_cmd(&["header"]);
    assert_eq!(code, 0, "header human failed: {stderr}");
    assert!(stdout.contains("Header"));
    assert!(stdout.contains("universe@0.1.0"));

    let (code, stdout, stderr) = inspect_cmd(&["header", "--format", "json"]);
    assert_eq!(code, 0, "header json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "header");
    assert!(json["data"]["package_identity"].as_str().unwrap().contains("universe"));

    // 3. sections
    let (code, stdout, stderr) = inspect_cmd(&["sections"]);
    assert_eq!(code, 0, "sections human failed: {stderr}");
    assert!(stdout.contains("MODULE_WORLD"));
    assert!(stdout.contains("SEMANTIC_WORLD"));
    assert!(stdout.contains("QUERY_IMAGE"));

    let (code, stdout, stderr) = inspect_cmd(&["sections", "--format", "json"]);
    assert_eq!(code, 0, "sections json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "sections");
    assert!(json["data"]["sections"].as_array().unwrap().len() >= 6);

    // 4. size
    let (code, stdout, stderr) = inspect_cmd(&["size"]);
    assert_eq!(code, 0, "size human failed: {stderr}");
    assert!(stdout.contains("Size"));
    assert!(stdout.contains("By section"));

    let (code, stdout, stderr) = inspect_cmd(&["size", "--format", "json"]);
    assert_eq!(code, 0, "size json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "size");
    assert!(json["data"]["file_size"].as_u64().unwrap() > 0);
}

#[test]
fn test_compatibility_and_dependency_commands() {
    // 5. compatibility
    let (code, stdout, stderr) = inspect_cmd(&["compatibility"]);
    assert_eq!(code, 0, "compatibility human failed: {stderr}");
    assert!(stdout.contains("Compatibility"));

    let (code, stdout, stderr) = inspect_cmd(&["compatibility", "--format", "json"]);
    assert_eq!(code, 0, "compatibility json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "compatibility");
    assert!(json["data"]["container_items"].is_array());

    // 6. dependencies
    let (code, stdout, stderr) = inspect_cmd(&["dependencies"]);
    assert_eq!(code, 0, "dependencies human failed: {stderr}");
    assert!(stdout.contains("Dependencies"));

    let (code, stdout, stderr) = inspect_cmd(&["dependencies", "--format", "json"]);
    assert_eq!(code, 0, "dependencies json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "dependencies");
    assert!(json["data"]["projects"].is_array());

    // 7. composition
    let (code, stdout, stderr) = inspect_cmd(&["composition"]);
    assert_eq!(code, 0, "composition human failed: {stderr}");
    assert!(stdout.contains("Composition"));

    let (code, stdout, stderr) = inspect_cmd(&["composition", "--format", "json"]);
    assert_eq!(code, 0, "composition json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "composition");
    assert!(json["data"]["root_package"].is_string());
}

#[test]
fn test_module_topology_commands() {
    // 8. modules
    let (code, stdout, stderr) = inspect_cmd(&["modules", "--tree"]);
    assert_eq!(code, 0, "modules tree human failed: {stderr}");
    assert!(stdout.contains("collections.array"));

    let (code, stdout, stderr) = inspect_cmd(&["modules", "--format", "json"]);
    assert_eq!(code, 0, "modules json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "modules");
    assert!(!json["data"]["modules"].as_array().unwrap().is_empty());

    // 9. imports
    let (code, stdout, stderr) = inspect_cmd(&["imports"]);
    assert_eq!(code, 0, "imports human failed: {stderr}");
    assert!(stdout.contains("Imports"));

    let (code, stdout, stderr) = inspect_cmd(&["imports", "--format", "json"]);
    assert_eq!(code, 0, "imports json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "imports");
    assert!(json["data"]["imports"].is_array());

    // 10. exports
    let (code, stdout, stderr) = inspect_cmd(&["exports", "--public-only"]);
    assert_eq!(code, 0, "exports human failed: {stderr}");
    assert!(stdout.contains("Exports"));

    let (code, stdout, stderr) = inspect_cmd(&["exports", "--format", "json"]);
    assert_eq!(code, 0, "exports json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "exports");
    assert!(json["data"]["modules"].is_object());
}

#[test]
fn test_symbol_and_search_commands() {
    // 11. symbols
    let (code, stdout, stderr) = inspect_cmd(&["symbols", "Array"]);
    assert_eq!(code, 0, "symbols human failed: {stderr}");
    assert!(stdout.contains("Array"));

    let (code, stdout, stderr) = inspect_cmd(&["symbols", "Array", "--format", "json"]);
    assert_eq!(code, 0, "symbols json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "symbols");
    assert!(json["data"]["matches"].is_array());

    // 12. references
    let (code, stdout, stderr) = inspect_cmd(&["references", "Array"]);
    assert_eq!(code, 0, "references human failed: {stderr}");
    assert!(stdout.contains("References to Array"));

    let (code, stdout, stderr) = inspect_cmd(&["references", "Array", "--format", "json"]);
    assert_eq!(code, 0, "references json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "references");
    assert_eq!(json["data"]["identity"].as_str(), Some("Array"));

    // 13. find
    let (code, stdout, stderr) = inspect_cmd(&["find", "Array", "--limit", "5"]);
    assert_eq!(code, 0, "find human failed: {stderr}");
    assert!(stdout.contains("Array"));

    let (code, stdout, stderr) = inspect_cmd(&["find", "Array", "--format", "json", "--limit", "5"]);
    assert_eq!(code, 0, "find json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "find");
    assert_eq!(json["data"]["query"].as_str(), Some("Array"));
}

#[test]
fn test_semantic_authority_commands() {
    // 14. semantic
    let (code, stdout, stderr) = inspect_cmd(&["semantic"]);
    assert_eq!(code, 0, "semantic human failed: {stderr}");
    assert!(stdout.contains("Semantic authority"));

    let (code, stdout, stderr) = inspect_cmd(&["semantic", "--format", "json"]);
    assert_eq!(code, 0, "semantic json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "semantic");
    assert!(json["data"]["type_graph_nodes"].as_u64().unwrap() > 0);

    // 15. types
    let (code, stdout, stderr) = inspect_cmd(&["types", "Array"]);
    assert_eq!(code, 0, "types human failed: {stderr}");
    assert!(stdout.contains("class Array"));

    let (code, stdout, stderr) = inspect_cmd(&["types", "Array", "--format", "json"]);
    assert_eq!(code, 0, "types json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "types");
    assert_eq!(json["data"]["focused_type"]["name"].as_str(), Some("Array"));

    // 16. conformances
    let (code, stdout, stderr) = inspect_cmd(&["conformances"]);
    assert_eq!(code, 0, "conformances human failed: {stderr}");
    assert!(stdout.contains("Conformances") || stdout.contains("Conforms to"));

    let (code, stdout, stderr) = inspect_cmd(&["conformances", "--format", "json"]);
    assert_eq!(code, 0, "conformances json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "conformances");
    assert!(json["data"]["items"].is_array());

    // 17. statics
    let (code, stdout, stderr) = inspect_cmd(&["statics"]);
    assert_eq!(code, 0, "statics human failed: {stderr}");
    assert!(stdout.contains("Static"));

    let (code, stdout, stderr) = inspect_cmd(&["statics", "--format", "json"]);
    assert_eq!(code, 0, "statics json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "statics");
    assert!(json["data"]["static_members"].is_array());
}

#[test]
fn test_query_and_impact_commands() {
    // 18. queries
    let (code, stdout, stderr) = inspect_cmd(&["queries"]);
    assert_eq!(code, 0, "queries human failed: {stderr}");
    assert!(stdout.contains("Portable query image"));

    let (code, stdout, stderr) = inspect_cmd(&["queries", "--format", "json"]);
    assert_eq!(code, 0, "queries json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "queries");
    assert!(json["data"]["roots_count"].as_u64().unwrap() > 0);

    // 19. impact
    let (code, stdout, stderr) = inspect_cmd(&["impact", "Array"]);
    assert_eq!(code, 0, "impact human failed: {stderr}");
    assert!(stdout.contains("Impact"));
    assert!(stdout.contains("Array"));

    let (code, stdout, stderr) = inspect_cmd(&["impact", "Array", "--format", "json"]);
    assert_eq!(code, 0, "impact json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "impact");
    assert_eq!(json["data"]["entity"].as_str(), Some("Array"));
}

#[test]
fn test_metadata_and_presentation_commands() {
    // 20. metadata
    let (code, stdout, stderr) = inspect_cmd(&["metadata"]);
    assert_eq!(code, 0, "metadata human failed: {stderr}");
    assert!(stdout.contains("Runtime metadata"));

    let (code, stdout, stderr) = inspect_cmd(&["metadata", "--format", "json"]);
    assert_eq!(code, 0, "metadata json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "metadata");
    assert_eq!(json["data"]["wrapper_schema"].as_u64(), Some(1));

    // 21. presentation
    let (code, stdout, stderr) = inspect_cmd(&["presentation"]);
    assert_eq!(code, 0, "presentation human failed: {stderr}");
    assert!(stdout.contains("Documentation"));

    let (code, stdout, stderr) = inspect_cmd(&["presentation", "--format", "json"]);
    assert_eq!(code, 0, "presentation json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "presentation");
    assert!(json["data"]["public_declarations"].as_u64().unwrap() > 0);

    // 22. source-maps
    let (code, stdout, stderr) = inspect_cmd(&["source-maps"]);
    assert_eq!(code, 0, "source-maps human failed: {stderr}");
    assert!(stdout.contains("Source maps"));

    let (code, stdout, stderr) = inspect_cmd(&["source-maps", "--format", "json"]);
    assert_eq!(code, 0, "source-maps json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "source-maps");
    assert!(json["data"]["source_files_count"].as_u64().unwrap() > 0);
}

#[test]
fn test_executable_and_disassembly_commands() {
    // 23. executable
    let (code, stdout, stderr) = inspect_cmd(&["executable"]);
    assert_eq!(code, 0, "executable human failed: {stderr}");
    assert!(stdout.contains("Portable executable"));

    let (code, stdout, stderr) = inspect_cmd(&["executable", "--format", "json"]);
    assert_eq!(code, 0, "executable json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "executable");
    assert_eq!(json["data"]["schema_version"].as_u64(), Some(1));

    // 24. disassemble
    let (code, stdout, stderr) = inspect_cmd(&["disassemble", "Array"]);
    assert_eq!(code, 0, "disassemble human failed: {stderr}");
    assert!(stdout.contains("Bytecode"));

    let (code, stdout, stderr) = inspect_cmd(&["disassemble", "Array", "--format", "json"]);
    assert_eq!(code, 0, "disassemble json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "disassemble");
    assert_eq!(json["data"]["callable"].as_str(), Some("Array"));

    // 25. callgraph
    let (code, stdout, stderr) = inspect_cmd(&["callgraph", "Array"]);
    assert_eq!(code, 0, "callgraph human failed: {stderr}");
    assert!(stdout.contains("Calls from Array"));

    let (code, stdout, stderr) = inspect_cmd(&["callgraph", "Array", "--format", "json"]);
    assert_eq!(code, 0, "callgraph json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "callgraph");
    assert_eq!(json["data"]["callable"].as_str(), Some("Array"));
}

#[test]
fn test_diff_commands() {
    let universe = universe_path();
    let universe_str = universe.to_str().expect("utf-8 universe path");

    // 26. diff
    let (code, stdout, stderr) = inspect_cmd(&["diff", universe_str]);
    assert_eq!(code, 0, "diff human failed: {stderr}");
    assert!(stdout.contains("Artifact diff"));
    assert!(stdout.contains("Summary"));

    let (code, stdout, stderr) = inspect_cmd(&["diff", universe_str, "--format", "json"]);
    assert_eq!(code, 0, "diff json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "diff");
    assert_eq!(json["data"]["modules_changed"].as_u64(), Some(0));
    assert!(json["data"]["sections_changed"].is_array());

    // 27. api-diff
    let (code, stdout, stderr) = inspect_cmd(&["api-diff", universe_str]);
    assert_eq!(code, 0, "api-diff human failed: {stderr}");
    assert!(stdout.contains("API diff"));

    let (code, stdout, stderr) = inspect_cmd(&["api-diff", universe_str, "--format", "json"]);
    assert_eq!(code, 0, "api-diff json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "api-diff");
    assert!(json["data"]["added"].is_array());
    assert!(json["data"]["unchanged_public_symbols_count"].as_u64().unwrap() > 0);

    // 28. size-diff
    let (code, stdout, stderr) = inspect_cmd(&["size-diff", universe_str]);
    assert_eq!(code, 0, "size-diff human failed: {stderr}");
    assert!(stdout.contains("Artifact size"));

    let (code, stdout, stderr) = inspect_cmd(&["size-diff", universe_str, "--format", "json"]);
    assert_eq!(code, 0, "size-diff json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "size-diff");
    assert_eq!(json["data"]["change_bytes"].as_i64(), Some(0));
}

#[test]
fn test_check_and_explain_commands() {
    // 29. check
    let (code, stdout, stderr) = inspect_cmd(&["check"]);
    assert_eq!(code, 0, "check human failed: {stderr}");
    assert!(stdout.contains("Consistency checks"));

    let (code, stdout, stderr) = inspect_cmd(&["check", "--format", "json"]);
    assert_eq!(code, 0, "check json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "check");
    assert!(json["data"]["internally_consistent"].is_boolean());

    // 30. explain
    let (code, stdout, stderr) = inspect_cmd(&["explain", "Array"]);
    assert_eq!(code, 0, "explain human failed: {stderr}");
    assert!(stdout.contains("Array"));

    let (code, stdout, stderr) = inspect_cmd(&["explain", "Array", "--format", "json"]);
    assert_eq!(code, 0, "explain json failed: {stderr}");
    let json = assert_json_envelope(&stdout, "explain");
    assert_eq!(json["data"]["identity"].as_str(), Some("Array"));
}

#[test]
fn test_error_handling_exit_codes() {
    // Non-existent artifact file -> ExitClass::Io (6)
    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["inspect", "nonexistent_artifact.telosc", "summary"])
        .output()
        .expect("run telos");
    let code = output.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(code, 6, "expected exit code 6 (Io) for missing file, got {code}");
    assert!(
        stderr.contains("input artifact not found"),
        "expected error message about missing artifact, got: {stderr}"
    );

    // Invalid CLI option -> ExitClass::Usage (2)
    let universe = universe_path();
    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["inspect", universe.to_str().unwrap(), "--invalid-option"])
        .output()
        .expect("run telos");
    let code = output.status.code().unwrap_or(-1);
    assert_eq!(code, 2, "expected exit code 2 (Usage) for invalid option, got {code}");

    // Unknown subcommand -> ExitClass::Usage (2)
    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["inspect", universe.to_str().unwrap(), "nonexistent-subcommand"])
        .output()
        .expect("run telos");
    let code = output.status.code().unwrap_or(-1);
    assert_eq!(code, 2, "expected exit code 2 (Usage) for unknown subcommand, got {code}");
}
