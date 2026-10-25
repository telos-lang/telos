//! `archon`: the package manager binary.

fn main() -> std::process::ExitCode {
    archon::cli::run(std::env::args_os())
}
