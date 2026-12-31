//! Stage 3 server integration test: drives [`telos_lsp::Backend`] through
//! `tower-lsp`'s real JSON-RPC transport over an in-process
//! [`tokio::io::duplex`] pipe (mirrors `tests/stage2_index.rs`'s transport
//! harness) — no subprocess spawn.
//!
//! Exercises `initialize` (advertising `completionProvider`) → `initialized`
//! → `didOpen` (a file defining a class, constructing an instance of it, and a
//! `receiver.` member-access line) → `textDocument/completion`, asserting the
//! receiver-aware completion surface contains the class's own selectors and
//! not an unrelated builtin (`docs/forge/units/U-LSP/plan.md` § Tests /
//! verification, Stage 3).

use serde_json::json;
use tower_lsp::lsp_types::Position;

use crate::support::{TestLsp, TestWorkspace, completion_labels};

#[tokio::test]
async fn completion_is_receiver_aware_for_a_constructed_user_class() {
    let mut lsp = TestLsp::start().await;

    let init = lsp.initialize(None).await;
    assert!(init["result"]["capabilities"]["completionProvider"].is_object(), "{init:#?}");

    let uri = "file:///workspace/main.telos";
    let text = concat!(
        "class Mover {\n",
        "  init Self() {}\n",
        "  move(_ x: Int, to dest: Int) -> Unit { }\n",
        "  speed -> Unit { }\n",
        "}\n",
        "let m = Mover();\n",
        "m.\n",
    );

    lsp.open_and_wait(uri, text).await;

    let response = lsp.completion(uri, Position { line: 6, character: 2 }).await;

    assert_eq!(response["result"]["isIncomplete"], json!(false), "{response:#?}");
    let items = response["result"]["items"].as_array().expect("completion list items array");

    let labels = completion_labels(&response);

    assert!(labels.iter().any(|label| label == "move(_,to)"), "{labels:#?}");
    assert!(labels.iter().any(|label| label == "speed"), "{labels:#?}");
    assert!(!labels.iter().any(|label| label == "ifTrue(_)"), "{labels:#?}");

    let move_item = items.iter().find(|item| item["label"] == json!("move(_,to)")).expect("move item present");

    assert_eq!(move_item["insertText"], json!("move(${1:x}, to: ${2:dest})"));

    for item in items {
        let rendered = item.to_string();
        assert!(!rendered.contains('≈'));
        assert!(!rendered.contains("Confidence"));
        assert!(!rendered.contains("Observed"));
    }

    lsp.finish().await;
}

#[tokio::test]
async fn completion_follows_constructor_assigned_field() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/service.telos";
    let text = concat!(
        "class Client {\n",
        "  init Self() {}\n",
        "  send() -> Unit { }\n",
        "}\n",
        "class Service {\n",
        "  init Self() { _client = Client() }\n",
        "  run() -> Unit {\n",
        "    _client.\n",
        "  }\n",
        "}\n",
    );

    lsp.open_and_wait(uri, text).await;

    let response = lsp.completion(uri, Position { line: 7, character: 12 }).await;

    let labels = completion_labels(&response);

    assert!(labels.iter().any(|label| label == "send()"), "{labels:#?}");
    assert!(!labels.iter().any(|label| label == "ifTrue(_)"), "{labels:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn completion_marks_partial_union_coverage() {
    let uri = "file:///workspace/union.telos";
    let text = "class Circle {\n  init Self() {}\n  stroke() -> Unit { }\n}\nclass Rectangle {\n  init Self() {}\n  fill() -> Unit { }\n}\nclass Canvas {\n  init Self() {}\n  draw(_ shape: Circle | Rectangle) -> Unit {\n    shape.\n  }\n}\nCanvas().draw(Circle())\nCanvas().draw(Rectangle())\n";

    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    lsp.open_and_wait(uri, text).await;

    let response = lsp.completion(uri, Position::new(11, 10)).await;
    assert_eq!(response["result"]["isIncomplete"], json!(false), "{response:#?}");
    let items = response["result"]["items"].as_array().expect("completion list items array");
    let stroke = items.iter().find(|item| item["label"] == "stroke()").expect("Circle member present");
    let fill = items.iter().find(|item| item["label"] == "fill()").expect("Rectangle member present");
    assert!(stroke["detail"].as_str().unwrap_or_default().contains("1/2"));
    assert!(fill["detail"].as_str().unwrap_or_default().contains("1/2"));
    let shared = items
        .iter()
        .find(|item| {
            let label = item["label"].as_str().unwrap_or_default();
            label != "stroke()" && label != "fill()" && item["detail"].as_str().unwrap_or_default().contains("2/2")
        })
        .expect("named shared Object member present with 2/2 coverage");
    assert!(shared["detail"].as_str().unwrap_or_default().contains("2/2"));

    lsp.notify(
        "workspace/didChangeConfiguration",
        json!({ "settings": { "telos": { "completion": { "showOperators": true } } } }),
    )
    .await;
    let with_ops = lsp.completion(uri, Position::new(11, 10)).await;
    assert_eq!(with_ops["result"]["isIncomplete"], json!(false), "{with_ops:#?}");
    let ops_items = with_ops["result"]["items"].as_array().expect("completion list items array");
    let eq_item = ops_items
        .iter()
        .find(|item| item["label"] == "==(_)")
        .expect("==(_) present when showOperators=true");
    assert!(eq_item["detail"].as_str().unwrap_or_default().contains("2/2"));

    lsp.finish().await;
}

#[tokio::test]
async fn import_completion_uses_published_module_queries() {
    let workspace = TestWorkspace::from_fixture_dir("import_completion");
    let uri = workspace.file_uri("main.telos");
    let text = "import .a as A\nimport .b as B\n";
    workspace.write("main.telos", text);

    let mut lsp = TestLsp::start().await;
    let before = lsp.counter_snapshot();
    lsp.initialize(Some(&workspace.uri())).await;
    lsp.open_and_wait(&uri, text).await;
    lsp.wait_for_publication_after(before).await;

    let response = lsp.completion(&uri, Position::new(1, 8)).await;
    let labels = completion_labels(&response);
    assert!(
        labels.iter().any(|label| label == "a"),
        "relative import completion must expose module a: {labels:#?}"
    );
    assert!(
        labels.iter().any(|label| label == "b"),
        "relative import completion must expose module b: {labels:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn cli_attribute_completion_filters_incomplete_prefix() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    let uri = "file:///workspace/args.telos";
    lsp.open_and_wait(uri, "@cli.env\ndata Args()\n").await;
    let response = lsp.completion(uri, Position { line: 0, character: 8 }).await;
    assert_eq!(completion_labels(&response), ["env", "envDelimiter"]);
    lsp.finish().await;
}

#[tokio::test]
async fn unrelated_attribute_prefix_does_not_receive_cli_completions() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    let uri = "file:///workspace/other.telos";
    lsp.open_and_wait(uri, "@other.env\ndata Args()\n").await;
    let response = lsp.completion(uri, Position { line: 0, character: 10 }).await;
    let labels = completion_labels(&response);
    assert!(!labels.iter().any(|l| l == "env" || l == "envDelimiter"), "{labels:#?}");
    lsp.finish().await;
}

#[tokio::test]
async fn cli_attribute_completion_updates_after_did_change() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    let uri = "file:///workspace/args_edit.telos";
    lsp.open_and_wait(uri, "@cli.env\ndata Args()\n").await;
    let before = lsp.completion(uri, Position { line: 0, character: 8 }).await;
    assert_eq!(completion_labels(&before), ["env", "envDelimiter"]);

    lsp.change_and_wait(uri, "@cli.hid\ndata Args()\n").await;
    let after = lsp.completion(uri, Position { line: 0, character: 8 }).await;
    let labels = completion_labels(&after);
    assert!(labels.iter().any(|l| l == "hidden"), "{labels:#?}");
    assert!(!labels.iter().any(|l| l == "envDelimiter"), "{labels:#?}");
    lsp.finish().await;
}
