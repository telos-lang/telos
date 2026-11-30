fn main() {
    for path in std::env::args().skip(1) {
        let source = std::fs::read_to_string(&path).expect("source file");
        let parsed = telos_ast::parse(&source, 0);
        println!("{}\t{}", path, parsed.errors.len());
    }
}
