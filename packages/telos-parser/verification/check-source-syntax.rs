fn main() {
    let mut files = 0;
    let mut diagnostics = 0;
    for path in std::env::args().skip(1) {
        files += 1;
        let source = std::fs::read_to_string(&path).expect("source file");
        let parsed = telos_ast::parse(&source, 0);
        for error in parsed.errors {
            diagnostics += 1;
            let line = source.as_bytes()[..error.range.start.min(source.len())]
                .iter()
                .filter(|&&byte| byte == b'\n')
                .count() + 1;
            println!("{path}:{line}: {error:?}");
        }
    }
    println!("{files} files, {diagnostics} syntax diagnostics");
    if diagnostics > 0 {
        std::process::exit(1);
    }
}
