use std::ffi::OsString;
use std::fs;

fn run_archon(args: &[&str]) -> u8 {
    archon::cli::execute(std::iter::once("archon").chain(args.iter().copied()).map(OsString::from))
}

#[test]
fn new_creates_binary_package_by_default() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("my_app");

    let code = run_archon(&["new", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 0);

    assert!(pkg_path.join("Archon.toml").is_file());
    assert!(pkg_path.join(".gitignore").is_file());
    assert!(pkg_path.join("src/.telos").is_file());
    assert!(pkg_path.join("src/main.telos").is_file());

    let manifest_content = fs::read_to_string(pkg_path.join("Archon.toml")).expect("read manifest");
    assert!(manifest_content.contains("name = \"my_app\""));
    assert!(manifest_content.contains("namespace = \"my_app\""));
    assert!(manifest_content.contains("[[bin]]"));
    assert!(manifest_content.contains("entry = \"my_app.main\""));

    let gitignore = fs::read_to_string(pkg_path.join(".gitignore")).expect("read gitignore");
    assert!(gitignore.contains("/.telos/"));
}

#[test]
fn new_creates_library_package_with_lib_flag() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("my_lib");

    let code = run_archon(&["new", pkg_path.to_str().unwrap(), "--lib"]);
    assert_eq!(code, 0);

    assert!(pkg_path.join("Archon.toml").is_file());
    assert!(pkg_path.join(".gitignore").is_file());
    assert!(pkg_path.join("src/.telos").is_file());
    assert!(pkg_path.join("src/lib.telos").is_file());
    assert!(pkg_path.join("tests/.telos").is_file());
    assert!(pkg_path.join("tests/smoke.telos").is_file());

    let manifest_content = fs::read_to_string(pkg_path.join("Archon.toml")).expect("read manifest");
    assert!(manifest_content.contains("name = \"my_lib\""));
    assert!(manifest_content.contains("namespace = \"my_lib\""));
    assert!(manifest_content.contains("[lib]"));
    assert!(manifest_content.contains("[tests]"));
    assert!(manifest_content.contains("namespace = \"my_lib_tests\""));
    assert!(manifest_content.contains("[[test]]"));
    assert!(manifest_content.contains("name = \"smoke\""));
}

#[test]
fn new_accepts_custom_name_and_namespace() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("dir_name");

    let code = run_archon(&["new", pkg_path.to_str().unwrap(), "--name", "custom-pkg", "--namespace", "custom_ns"]);
    assert_eq!(code, 0);

    let manifest_content = fs::read_to_string(pkg_path.join("Archon.toml")).expect("read manifest");
    assert!(manifest_content.contains("name = \"custom-pkg\""));
    assert!(manifest_content.contains("namespace = \"custom_ns\""));
    assert!(manifest_content.contains("entry = \"custom_ns.main\""));
}

#[test]
fn new_rejects_existing_non_empty_dir() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("non_empty");
    fs::create_dir_all(&pkg_path).expect("create dir");
    fs::write(pkg_path.join("unrelated.txt"), "hello").expect("write file");

    let code = run_archon(&["new", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 1);
    assert!(!pkg_path.join("Archon.toml").exists());
}

#[test]
fn new_rejects_existing_file() {
    let temp = tempfile::tempdir().expect("tempdir");
    let file_path = temp.path().join("regular_file");
    fs::write(&file_path, "hello").expect("write file");

    let code = run_archon(&["new", file_path.to_str().unwrap()]);
    assert_eq!(code, 1);
}

#[test]
fn init_initializes_empty_directory() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("empty_init");
    fs::create_dir_all(&pkg_path).expect("create dir");

    let code = run_archon(&["init", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 0);

    assert!(pkg_path.join("Archon.toml").is_file());
    assert!(pkg_path.join(".gitignore").is_file());
    assert!(pkg_path.join("src/.telos").is_file());
    assert!(pkg_path.join("src/main.telos").is_file());
}

#[test]
fn init_preserves_existing_main_ph_and_infers_bin() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("user_code");
    let src_dir = pkg_path.join("src");
    fs::create_dir_all(&src_dir).expect("create src");
    let custom_main = "public fn main() -> Int {\n    42\n}\n";
    fs::write(src_dir.join("main.telos"), custom_main).expect("write main");

    let code = run_archon(&["init", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 0);

    assert_eq!(fs::read_to_string(src_dir.join("main.telos")).unwrap(), custom_main);
    assert!(pkg_path.join("Archon.toml").is_file());
    let manifest = fs::read_to_string(pkg_path.join("Archon.toml")).unwrap();
    assert!(manifest.contains("[[bin]]"));
}

#[test]
fn init_preserves_existing_lib_ph_and_infers_lib() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("user_lib");
    let src_dir = pkg_path.join("src");
    fs::create_dir_all(&src_dir).expect("create src");
    let custom_lib = "public fn compute() -> Int {\n    100\n}\n";
    fs::write(src_dir.join("lib.telos"), custom_lib).expect("write lib");

    let code = run_archon(&["init", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 0);

    assert_eq!(fs::read_to_string(src_dir.join("lib.telos")).unwrap(), custom_lib);
    let manifest = fs::read_to_string(pkg_path.join("Archon.toml")).unwrap();
    assert!(manifest.contains("[lib]"));
}

#[test]
fn init_appends_to_existing_gitignore() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("repo");
    fs::create_dir_all(&pkg_path).expect("create dir");
    fs::write(pkg_path.join(".gitignore"), "target/\n*.log\n").expect("write gitignore");

    let code = run_archon(&["init", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 0);

    let gitignore = fs::read_to_string(pkg_path.join(".gitignore")).unwrap();
    assert!(gitignore.contains("target/"));
    assert!(gitignore.contains("/.telos/"));
}

#[test]
fn init_refuses_when_archon_toml_already_exists() {
    let temp = tempfile::tempdir().expect("tempdir");
    let pkg_path = temp.path().join("existing");
    fs::create_dir_all(&pkg_path).expect("create dir");
    fs::write(
        pkg_path.join("Archon.toml"),
        "[package]\nname=\"foo\"\nnamespace=\"foo\"\nversion=\"0.1.0\"\n[lib]\n",
    )
    .expect("write manifest");

    let code = run_archon(&["init", pkg_path.to_str().unwrap()]);
    assert_eq!(code, 1);
}
