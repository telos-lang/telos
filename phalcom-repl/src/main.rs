//! `phalcom-repl` binary: runs the shared interactive REPL.

fn main() -> Result<(), reedline::ReedlineError> {
    phalcom_repl::interactive::run()
}
