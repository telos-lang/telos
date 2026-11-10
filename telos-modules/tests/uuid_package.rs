use std::fs;
use std::path::{Path, PathBuf};
use telos_ast::parse;
use telos_common::source_layout::is_telos_source_file_name;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{FilesystemSourceProvider, ModuleKind, SourceProvider};
use telos_modules::{InterfaceBuilder, ModuleId, ModulePath};

#[test]
fn uuid_package_and_conformance_sources_parse_and_export() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../packages/uuid");
    let mut universe = ProjectUniverse::new();
    let manifest = root.join("Archon.toml");
    let project_id = universe.load_root(&manifest).expect("UUID manifest loads");
    let project = universe.get_project(project_id).expect("UUID project");
    assert_eq!(project.manifest.as_ref().unwrap().namespace.as_str(), "uuid");
    let provider = FilesystemSourceProvider::new();
    let unit = provider.locate(project, &ModulePath::root()).expect("UUID package locates");
    assert_eq!(unit.kind, ModuleKind::Package);

    for dir in [root.join("src"), root.join("tests/src")] {
        for entry in fs::read_dir(dir).expect("source directory") {
            let path = entry.expect("source entry").path();
            if path.file_name().and_then(|name| name.to_str()).is_some_and(is_telos_source_file_name) {
                let parsed = parse(&fs::read_to_string(&path).unwrap(), 0);
                assert!(parsed.errors.is_empty(), "{}: {:?}", path.display(), parsed.errors);
                if path == root.join("src/.telos") {
                    let interface = InterfaceBuilder::build(ModuleId::resolved(project_id, ModulePath::root()), ModuleKind::Package, &parsed.program)
                        .expect("UUID interface builds");
                    for name in [
                        "UUID",
                        "UUIDVersion",
                        "UUIDVariant",
                        "UUIDParseError",
                        "UUIDBytesError",
                        "UUIDGenerationError",
                        "UUIDv7Generator",
                        "TaggedUUID",
                        "UUIDv7",
                        "UUIDv7ParseError",
                    ] {
                        assert!(interface.getter_route(name).is_some(), "missing UUID export {name}");
                    }
                }
            }
        }
    }
    let tests = root.join("tests");
    universe.load_root(&tests).expect("UUID tests manifest loads");

    let sha1 = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/universe/src/crypto/sha1.telos");
    let parsed = parse(&fs::read_to_string(sha1).unwrap(), 0);
    assert!(parsed.errors.is_empty(), "SHA-1 module: {:?}", parsed.errors);
    let sha1_interface = InterfaceBuilder::build(ModuleId::universe(ModulePath::root()), ModuleKind::Module, &parsed.program).expect("SHA-1 interface builds");
    assert!(sha1_interface.getter_route("SHA1").is_some());

    let bytes = root.join("../universe/src/collections/bytes.telos");
    let parsed = parse(&fs::read_to_string(bytes).unwrap(), 0);
    assert!(parsed.errors.is_empty(), "Bytes module: {:?}", parsed.errors);
    let bytes_interface = InterfaceBuilder::build(ModuleId::universe(ModulePath::root()), ModuleKind::Module, &parsed.program).expect("Bytes interface builds");
    assert!(bytes_interface.getter_route("Bytes").is_some());
}
