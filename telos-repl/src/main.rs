//! `telos-repl` binary: runs the shared interactive REPL.

fn main() -> Result<(), reedline::ReedlineError> {
    telos_repl::interactive::run()
}
