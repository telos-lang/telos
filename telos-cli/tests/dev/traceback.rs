use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn telos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_telos"))
}

fn run_bin(args: &[&str]) -> Output {
    Command::new(telos_bin())
        .args(["dev", "run"])
        .args(args)
        .output()
        .expect("failed to spawn the `telos` binary")
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut in_esc = false;
    for c in s.chars() {
        if c == '\x1B' {
            in_esc = true;
        } else if in_esc {
            if c.is_ascii_alphabetic() {
                in_esc = false;
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn test_json_traceback_format() {
    let file_path = std::env::temp_dir().join(format!("traceback_json_{}.telos", std::process::id()));
    fs::write(
        &file_path,
        "class Test {\n  init Self() {}\n  foo -> Dynamic { return self.bar }\n  bar -> Dynamic { return 1.missing }\n}\nTest().foo\n",
    )
    .unwrap();

    let output = run_bin(&["--trace-format", "json", file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(r#"{"ev":"traceback""#), "Must be JSON: {}", stderr);
    assert!(stderr.contains(r#""name":"foo""#), "Must contain method foo: {}", stderr);
    assert!(stderr.contains(r#""name":"bar""#), "Must contain method bar: {}", stderr);
}

#[test]
fn extraction_caret_uses_the_checked_helper_caller_and_preserves_the_producer() {
    let file = std::env::temp_dir().join(format!("traceback_extraction_{}.telos", std::process::id()));
    let samples = [
        (
            "let outcome: Result<Int, String> = Result::Error(\"sensitive\")\noutcome.unwrap\n",
            "outcome.unwrap",
            "in unwrap",
        ),
        (
            "let absent: Option<Int> = None\nabsent.expect(\"required\")\n",
            "absent.expect(\"required\")",
            "in expect(_)",
        ),
        (
            "from universe.diagnostic.protocol import MessageError\nlet failure: Result<Int, MessageError> = Result::Error(MessageError(\"failure\"))\nfailure.get()\n",
            "failure.get()",
            "in get()",
        ),
        (
            "from universe.diagnostic.protocol import MessageError\nlet fail: () -> Int = || { throw MessageError(\"failure\") }\nfail.attempt().get()\n",
            "fail.attempt().get()",
            "in get()",
        ),
        (
            "let outcome: Result<Int, String> = Result::Ok(3)\noutcome.expectErr(\"failure expected\")\n",
            "outcome.expectErr(\"failure expected\")",
            "in expectErr(_)",
        ),
        (
            "class Own {\n  init Self() {}\n  unwrap -> Never { throw Error(\"own origin\") }\n}\nOwn().unwrap\n",
            "throw Error(\"own origin\")",
            "in unwrap",
        ),
    ];
    for (source, primary_line, producer) in samples {
        fs::write(&file, source).unwrap();
        let output = run_bin(&[file.to_str().unwrap()]);
        let _ = fs::remove_file(&file);
        let stderr = strip_ansi(&String::from_utf8_lossy(&output.stderr));
        assert!(!output.status.success(), "{source}");
        let (frames, snippet) = stderr.split_once('×').unwrap_or_else(|| panic!("{stderr}"));
        assert!(frames.contains(producer), "{stderr}");
        assert!(snippet.contains(primary_line), "{stderr}");
        assert!(!snippet.contains("sensitive"), "{stderr}");
    }
}

#[test]
fn awaited_failure_reports_the_producer_and_observer_on_their_own_fibers() {
    let file = std::env::temp_dir().join(format!("traceback_await_{}.telos", std::process::id()));
    fs::write(
        &file,
        r#"from universe.concurrency import Future
fn producer() -> Int {
  throw Error("original producer")
}
let job = Future.async<Int>(|| { producer() })
job.await
"#,
    )
    .unwrap();
    let output = run_bin(&["--trace-format", "json", file.to_str().unwrap()]);
    let _ = fs::remove_file(&file);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let events: Vec<_> = stderr
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|event| event["ev"] == "traceback")
        .collect();
    assert_eq!(events.len(), 1, "{stderr}");
    assert_eq!(events[0]["error"]["message"], "original producer");
    let frames = events[0]["frames"].as_array().unwrap();
    let at = |name: &str| {
        let mut matching = frames.iter().filter(|frame| frame["name"] == name);
        let frame = matching.next().unwrap_or_else(|| panic!("missing {name} in {stderr}"));
        assert!(matching.next().is_none(), "duplicate {name} in {stderr}");
        frame
    };
    let producer = at("producer()");
    let observer = at("[await]");
    assert_eq!(producer["line"], 3);
    assert_eq!(observer["line"], 6);
    assert_ne!(producer["fiber"], observer["fiber"]);
    assert_eq!(at("Error.raise()")["fiber"], producer["fiber"]);
    assert!(!stderr.contains("rethrowOccurrence"));
}

#[test]
fn test_list_spread_traceback_includes_spread_site() {
    let file_path = std::env::temp_dir().join(format!("traceback_list_spread_{}.telos", std::process::id()));
    fs::write(
        &file_path,
        "from universe.iteration import Iter, Iterate\n\nclass BrokenIter {\n  init Self() {}\n  next -> Option<Int> { throw Error(\"iterator value boom\") }\n}\nimpl Iter for BrokenIter { type Item = Int }\n\nclass Broken {\n  init Self() {}\n  iter -> BrokenIter { BrokenIter() }\n}\nimpl Iterate for Broken {\n  type Item = Int\n  type Cursor = BrokenIter\n}\n\n[*Broken()]\n",
    )
    .unwrap();

    let output = run_bin(&["--trace-format", "json", file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("iterator value boom"), "Must contain iterator error: {stderr}");
    assert!(stderr.contains(r#""name":"next""#), "Must contain canonical next frame: {stderr}");
    assert!(stderr.contains(r#""line":18"#), "Must contain List spread caller line: {stderr}");
}

#[test]
fn test_labeled_spread_traceback_includes_spread_site() {
    let file_path = std::env::temp_dir().join(format!("traceback_labeled_spread_{}.telos", std::process::id()));
    fs::write(
        &file_path,
        "class BadKey {\n  mut _enabled: Bool\n  init Self() { _enabled = false }\n  enable() -> Unit { _enabled = true }\n  hash -> Int { if (_enabled) { throw Error(\"hash boom\") }; 1 }\n}\nlet key = BadKey()\nlet source = Map { [key]: 1 }\nkey.enable()\nMap { **source }\n",
    )
    .unwrap();

    let output = run_bin(&["--trace-format", "json", file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Map key in ** expansion must be Symbol; got object"),
        "Must contain labeled-spread key diagnostic: {stderr}"
    );
    assert!(stderr.contains(r#""line":10"#), "Must contain Map spread caller line: {stderr}");
}

#[test]
fn test_recursion_collapse() {
    let file_path = std::env::temp_dir().join(format!("traceback_collapse_{}.telos", std::process::id()));
    // Create a loop recursion where go calls itself repeatedly.
    // In Telos, MAX_CALL_DEPTH is 256. 256 > 3, so repeat collapse should trigger.
    fs::write(
        &file_path,
        "class Boom {\n  init Self() {}\n  go(_ n: Int) -> Int { return self.go(n + 1) }\n}\nBoom().go(0)\n",
    )
    .unwrap();

    let output = run_bin(&[file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = strip_ansi(&String::from_utf8_lossy(&output.stderr));
    assert!(stderr.contains("[previous frame repeated"), "Must collapse repeating frames: {}", stderr);
}

#[test]
fn test_budget_elision() {
    let file_path = std::env::temp_dir().join(format!("traceback_budget_{}.telos", std::process::id()));
    let mut code = String::new();
    code.push_str("class Boom {\n  init Self() {}\n");
    for i in 0..45 {
        if i == 44 {
            code.push_str(&format!("  f{}(_ n: Int) -> Dynamic {{ return 1.missing }}\n", i));
        } else {
            code.push_str(&format!("  f{}(_ n: Int) -> Dynamic {{ return self.f{}(n) }}\n", i, i + 1));
        }
    }
    code.push_str("}\nBoom().f0(0)\n");
    fs::write(&file_path, code).unwrap();

    let output = run_bin(&[file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = strip_ansi(&String::from_utf8_lossy(&output.stderr));
    assert!(stderr.contains("frames elided"), "Must elide middle frames: {}", stderr);
}

#[test]
fn test_native_frame_rendering() {
    let file_path = std::env::temp_dir().join(format!("traceback_native_{}.telos", std::process::id()));
    // trigger a runtime error inside a native method send, e.g. Number.missing
    fs::write(&file_path, "1.missing\n").unwrap();

    let output = run_bin(&[file_path.to_str().unwrap()]);
    let _ = fs::remove_file(&file_path);

    let stderr = strip_ansi(&String::from_utf8_lossy(&output.stderr));
    // It should synthesize a native frame for the dynamic send target
    assert!(stderr.contains("[native]"), "Must render native frame line: {}", stderr);
}

static COLOR_TEST_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn assert_color_invariance(source: &str, extra_args: &[&str]) {
    let id = COLOR_TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let file_path = std::env::temp_dir().join(format!("color_invariance_{}_{}.telos", std::process::id(), id));
    fs::write(&file_path, source).unwrap();

    let file_str = file_path.to_str().unwrap();
    let mut args_colored = vec!["--color", "always"];
    args_colored.extend(extra_args);
    args_colored.push(file_str);

    let mut args_plain = vec!["--color", "never"];
    args_plain.extend(extra_args);
    args_plain.push(file_str);

    let output_colored = run_bin(&args_colored);
    let output_plain = run_bin(&args_plain);
    let _ = fs::remove_file(&file_path);

    let stderr_colored = String::from_utf8_lossy(&output_colored.stderr);
    let stderr_plain = String::from_utf8_lossy(&output_plain.stderr);

    let stripped_colored = strip_ansi(&stderr_colored);
    assert_eq!(
        stripped_colored, stderr_plain,
        "Color-off invariance failure on stderr!\n\n=== Stripped Colored ===\n{}\n\n=== Never Color ===\n{}",
        stripped_colored, stderr_plain
    );

    let stdout_colored = String::from_utf8_lossy(&output_colored.stdout);
    let stdout_plain = String::from_utf8_lossy(&output_plain.stdout);
    let stripped_stdout = strip_ansi(&stdout_colored);
    assert_eq!(
        stripped_stdout, stdout_plain,
        "Color-off invariance failure on stdout!\n\n=== Stripped Colored ===\n{}\n\n=== Never Color ===\n{}",
        stripped_stdout, stdout_plain
    );
}

#[test]
fn test_color_invariance_runtime_base() {
    assert_color_invariance(
        "class Test {\n  init Self() {}\n  foo -> Dynamic { return self.bar }\n  bar -> Dynamic { return 1.missing }\n}\nTest().foo\n",
        &[],
    );
}

#[test]
fn test_color_invariance_runtime_fiber() {
    assert_color_invariance("let worker = Fiber(|| {\n  1.missing\n})\nworker.call()\n", &[]);
}

#[test]
fn test_color_invariance_syntax_error() {
    assert_color_invariance("1 + \n", &[]);
}

#[test]
fn test_color_invariance_compile_error() {
    assert_color_invariance("break\n", &[]);
}

#[test]
fn test_color_invariance_disasm() {
    let source = "1 + 2\n";
    let output_colored = Command::new(telos_bin())
        .args(["--color", "always", "dev", "disasm", "--source", source])
        .output()
        .expect("failed to spawn `telos` binary");
    let output_plain = Command::new(telos_bin())
        .args(["--color", "never", "dev", "disasm", "--source", source])
        .output()
        .expect("failed to spawn `telos` binary");

    let stdout_colored = String::from_utf8_lossy(&output_colored.stdout);
    let stdout_plain = String::from_utf8_lossy(&output_plain.stdout);

    let stripped_colored = strip_ansi(&stdout_colored);
    assert_eq!(
        stripped_colored, stdout_plain,
        "Color-off invariance failure on disasm stdout!\n\n=== Stripped Colored ===\n{}\n\n=== Never Color ===\n{}",
        stripped_colored, stdout_plain
    );
}
