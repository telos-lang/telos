//! The send-arity limit as `telos dev run` reports it. The compiler-level
//! limit checks live in `telos-core`'s `execution/send_arity.rs`.

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn positional_arguments(count: usize) -> String {
    (0..count).map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

fn strip_ansi(s: &str) -> String {
    let mut output = String::new();
    let mut in_escape = false;
    for character in s.chars() {
        if character == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if character.is_ascii_alphabetic() {
                in_escape = false;
            }
        } else {
            output.push(character);
        }
    }
    output
}

#[test]
fn cli_reports_oversized_send_as_a_single_compile_diagnostic() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time must be after epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("telos_send_arity_limit_{}_{}.telos", std::process::id(), unique));
    fs::write(&path, format!("let target: Dynamic = 0\ntarget.send({})\n", positional_arguments(256))).expect("fixture source must be written");

    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["dev", "run"])
        .arg(&path)
        .env_remove("RUST_LOG")
        .env_remove("RUST_LOG_STYLE")
        .output()
        .expect("telos binary must run");
    fs::remove_file(&path).expect("fixture source must be removed");

    assert_eq!(output.status.code(), Some(65));
    let stderr = strip_ansi(&String::from_utf8_lossy(&output.stderr));
    assert!(
        stderr.contains("error[compiler.arity_limit]: message send has 256 arguments; bytecode supports at most 255"),
        "unexpected stderr:\n{stderr}"
    );
    assert!(!stderr.contains("Traceback"));
}
