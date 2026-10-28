fn main() {
    phalcom_toolchain_info::emit_cargo_build_metadata(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
}
