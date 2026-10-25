//! `telos`: the compiler driver binary.

fn main() -> std::process::ExitCode {
    telos_cli::run(std::env::args_os())
}
